use std::net::TcpStream;
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

use super::http::{mime_for_asset, write_simple};
use super::remote::percent_decode;

const BRIDGE_JS_TMPL: &str = r#"<script data-sli-bridge="1">(function(){
  var MEDIA_ID=__MEDIA_ID__;
  function detect(){
    try{
      if(window.SLI&&typeof window.SLI.getSlideCount==="function"){
        return{total:Number(window.SLI.getSlideCount())||0,current:Number(window.SLI.getCurrentSlide&&window.SLI.getCurrentSlide())||0};
      }
      if(window.Reveal&&typeof window.Reveal.getTotalSlides==="function"){
        var idx=window.Reveal.getIndices?window.Reveal.getIndices():{h:0};
        return{total:Number(window.Reveal.getTotalSlides())||0,current:Number(idx.h)||0};
      }
      var list=document.querySelectorAll(".slides > section, [data-slide], .slide");
      if(list.length>1){
        var cur=0;
        for(var i=0;i<list.length;i++){
          var c=list[i].classList;
          if(c&&(c.contains("active")||c.contains("present")||c.contains("current"))){cur=i;break;}
        }
        return{total:list.length,current:cur};
      }
    }catch(_){}
    return{total:0,current:0};
  }
  function sendMeta(){
    try{
      var d=detect();
      var canScroll=(document.documentElement.scrollHeight||0)>(window.innerHeight||0)+20;
      window.parent&&window.parent.postMessage({type:"sli:meta",mediaId:MEDIA_ID,totalSlides:d.total,currentSlide:d.current,title:document.title||"",canScroll:canScroll},"*");
    }catch(_){}
  }
  function fireKey(key,code,kc){
    var target=document.activeElement&&document.activeElement!==document.body?document.activeElement:document;
    var opts={key:key,code:code,keyCode:kc,which:kc,bubbles:true,cancelable:true};
    target.dispatchEvent(new KeyboardEvent("keydown",opts));
    window.dispatchEvent(new KeyboardEvent("keydown",opts));
    target.dispatchEvent(new KeyboardEvent("keyup",opts));
  }
  window.addEventListener("message",function(ev){
    var d=ev.data;
    if(!d||d.type!=="sli:cmd")return;
    var act=d.action;
    try{
      if(act==="next"){
        if(window.SLI&&typeof window.SLI.next==="function")window.SLI.next();
        else if(window.Reveal&&typeof window.Reveal.next==="function")window.Reveal.next();
        else fireKey("ArrowRight","ArrowRight",39);
        setTimeout(sendMeta,60);
      }else if(act==="prev"){
        if(window.SLI&&typeof window.SLI.prev==="function")window.SLI.prev();
        else if(window.Reveal&&typeof window.Reveal.prev==="function")window.Reveal.prev();
        else fireKey("ArrowLeft","ArrowLeft",37);
        setTimeout(sendMeta,60);
      }else if(act==="goto"){
        var n=Number(d.slideIndex||0);
        if(window.SLI&&typeof window.SLI.goto==="function")window.SLI.goto(n);
        else if(window.Reveal&&typeof window.Reveal.slide==="function")window.Reveal.slide(n);
        setTimeout(sendMeta,60);
      }else if(act==="scrollDown"){
        window.scrollBy({top:Math.round((window.innerHeight||720)*0.72),behavior:"smooth"});
      }else if(act==="scrollUp"){
        window.scrollBy({top:-Math.round((window.innerHeight||720)*0.72),behavior:"smooth"});
      }else if(act==="scrollPct"){
        var mx=Math.max(0,(document.documentElement.scrollWidth||0)-(window.innerWidth||0));
        var my=Math.max(0,(document.documentElement.scrollHeight||0)-(window.innerHeight||0));
        window.scrollTo({left:mx*(Number(d.xPct)||0),top:my*(Number(d.yPct)||0),behavior:"auto"});
      }else if(act==="clickPct"){
        var x=(Number(d.xPct)||0)*(window.innerWidth||1280);
        var y=(Number(d.yPct)||0)*(window.innerHeight||720);
        var el=document.elementFromPoint(x,y);
        if(el){if(el.focus)el.focus();if(el.click)el.click();}
        setTimeout(sendMeta,80);
      }else if(act==="key"&&d.key){
        var k=String(d.key);
        fireKey(k,k,k.length===1?k.charCodeAt(0):0);
        setTimeout(sendMeta,60);
      }else if(act==="reload"){
        window.location.reload();
      }
    }catch(_){}
  });
  window.addEventListener("load",function(){
    sendMeta();
    try{if(window.Reveal&&typeof window.Reveal.on==="function")window.Reveal.on("slidechanged",sendMeta);}catch(_){}
  });
  window.addEventListener("hashchange",function(){setTimeout(sendMeta,40);});
  if(document.readyState==="complete"||document.readyState==="interactive")setTimeout(sendMeta,30);
})();</script>"#;

fn inject_bridge_html(raw: &[u8], media_id: &str, inject_base: bool) -> Vec<u8> {
    let text = String::from_utf8_lossy(raw);
    let media_json = serde_json::to_string(media_id).unwrap_or_else(|_| "\"\"".into());
    let script = BRIDGE_JS_TMPL.replace("__MEDIA_ID__", &media_json);
    let lower = text.to_ascii_lowercase();

    let mut out = if inject_base && !lower.contains("<base") {
        let base_tag = format!("<base href=\"/api/live-html/{media_id}/\">");
        if let Some(pos) = lower.find("<head>") {
            let idx = pos + 6;
            format!("{}{base_tag}{}", &text[..idx], &text[idx..])
        } else if let Some(pos) = lower.find("<head ") {
            if let Some(end) = lower[pos..].find('>') {
                let idx = pos + end + 1;
                format!("{}{base_tag}{}", &text[..idx], &text[idx..])
            } else {
                format!("{base_tag}{text}")
            }
        } else {
            format!("{base_tag}{text}")
        }
    } else {
        text.into_owned()
    };

    let lower_out = out.to_ascii_lowercase();
    if let Some(pos) = lower_out.rfind("</body>") {
        out.insert_str(pos, &script);
    } else if let Some(pos) = lower_out.rfind("</html>") {
        out.insert_str(pos, &script);
    } else {
        out.push_str(&script);
    }
    out.into_bytes()
}

fn safe_subpath_join(base_dir: &Path, rel: &str) -> Option<PathBuf> {
    let decoded = percent_decode(rel);
    let clean = decoded.trim_start_matches('/');
    if clean.is_empty() {
        return None;
    }
    let rel_path = Path::new(clean);
    for comp in rel_path.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return None;
        }
    }
    let canon_base = std::fs::canonicalize(base_dir).ok()?;
    let canon_target = std::fs::canonicalize(canon_base.join(rel_path)).ok()?;
    if canon_target.starts_with(&canon_base) && canon_target.is_file() {
        Some(canon_target)
    } else {
        None
    }
}

pub fn serve_live_html_route(stream: &mut TcpStream, app: &AppHandle, tail: &str) {
    let Some(st) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let (media_id, rel_path) = tail.split_once('/').unwrap_or((tail, ""));
    let Ok(Some(asset)) = st.find_media(media_id) else {
        write_simple(stream, 404, "text/plain", b"HTML asset not found");
        return;
    };
    let Some(fp) = asset.path.strip_prefix("live://html/file:") else {
        write_simple(stream, 400, "text/plain", b"Not local HTML");
        return;
    };

    if rel_path.is_empty() {
        let inject_base = !tail.ends_with('/');
        match std::fs::read(fp) {
            Ok(bytes) => {
                let injected = inject_bridge_html(&bytes, media_id, inject_base);
                write_simple(stream, 200, "text/html; charset=utf-8", &injected);
            }
            Err(_) => write_simple(stream, 404, "text/plain", b"HTML file missing on disk"),
        }
        return;
    }

    let Some(parent) = Path::new(fp).parent() else {
        write_simple(stream, 404, "text/plain", b"HTML base directory missing");
        return;
    };
    let Some(target) = safe_subpath_join(parent, rel_path) else {
        write_simple(stream, 404, "text/plain", b"HTML asset file not found");
        return;
    };
    match std::fs::read(&target) {
        Ok(bytes) => {
            let lower = target.to_string_lossy().to_ascii_lowercase();
            write_simple(stream, 200, mime_for_asset(&lower), &bytes);
        }
        Err(_) => write_simple(stream, 404, "text/plain", b"Failed reading HTML asset"),
    }
}
