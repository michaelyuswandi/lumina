pub const PHONE_CAM_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no"/>
<title>Lumina Phone Camera</title>
<style>
  *{box-sizing:border-box;margin:0;padding:0}
  body{background:#090b10;color:#f1f5f9;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;height:100dvh;display:flex;flex-direction:column;overflow:hidden}
  .top{display:flex;align-items:center;justify-content:space-between;padding:10px 14px;background:rgba(15,23,42,.88);border-bottom:1px solid rgba(255,255,255,.1);z-index:5}
  .brand{font-weight:700;font-size:14px;letter-spacing:.03em;display:flex;align-items:center;gap:8px}
  .badge{font-size:11px;font-weight:700;padding:3px 8px;border-radius:999px;background:#1e293b;color:#94a3b8}
  .badge.ok{background:#14532d;color:#86efac}
  .badge.live{background:#991b1b;color:#fecaca}
  .stage{position:relative;flex:1;background:#000;display:flex;align-items:center;justify-content:center;overflow:hidden}
  video{width:100%;height:100%;object-fit:contain;background:#000}
  video.mirror{transform:scaleX(-1)}
  .overlay{position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;padding:24px;text-align:center;background:rgba(9,11,16,.84)}
  .overlay.hidden{display:none}
  .btn-start{padding:14px 28px;border-radius:12px;border:none;background:#2563eb;color:#fff;font-size:16px;font-weight:700;cursor:pointer}
  .err{color:#fca5a5;font-size:13px;max-width:340px;line-height:1.45}
  .hint{color:#94a3b8;font-size:12px;max-width:320px;line-height:1.45}
  .bar{display:flex;flex-wrap:wrap;gap:8px;align-items:center;justify-content:center;padding:10px 12px;background:rgba(15,23,42,.92);border-top:1px solid rgba(255,255,255,.1)}
  .ctl{height:34px;padding:0 12px;border-radius:8px;border:1px solid rgba(255,255,255,.16);background:#1e293b;color:#f8fafc;font-size:12px;font-weight:600;cursor:pointer}
  .ctl.active{background:#1d4ed8;border-color:#60a5fa}
  .ctl.stop{background:#7f1d1d;border-color:#ef4444}
  select.ctl{padding-right:8px}
</style>
</head>
<body>
<div class="top">
  <div class="brand"><span>Lumina Cam</span><span id="slotTag" style="color:#93c5fd;font-size:12px"></span></div>
  <span id="statusBadge" class="badge">Standby</span>
</div>
<div class="stage">
  <video id="preview" autoplay muted playsinline></video>
  <div id="overlay" class="overlay">
    <div style="font-size:18px;font-weight:700">Wireless Sanctuary Camera</div>
    <div class="hint">Pastikan HP terhubung ke Wi-Fi lokal yang sama dengan komputer Lumina.</div>
    <button id="startBtn" class="btn-start">Mulai Kamera</button>
    <div id="errBox" class="err"></div>
  </div>
</div>
<div class="bar">
  <button id="flipBtn" class="ctl">Balik Lensa</button>
  <select id="resSel" class="ctl">
    <option value="1080p30">1080p · 30fps</option>
    <option value="720p60">720p · 60fps</option>
    <option value="720p30">720p · 30fps</option>
  </select>
  <button id="audioBtn" class="ctl">Audio: Off</button>
  <button id="mirrorBtn" class="ctl">Mirror</button>
  <button id="stopBtn" class="ctl stop" style="display:none">Stop</button>
</div>
<script>
const qs = new URLSearchParams(location.search);
const slot = (qs.get("slot") || "cam1").trim();
const pin = (qs.get("pin") || "").trim();
const label = (qs.get("name") || "Phone Cam").trim();
document.getElementById("slotTag").textContent = label + " (" + slot + ")";

const preview = document.getElementById("preview");
const overlay = document.getElementById("overlay");
const errBox = document.getElementById("errBox");
const statusBadge = document.getElementById("statusBadge");
const startBtn = document.getElementById("startBtn");
const stopBtn = document.getElementById("stopBtn");
const flipBtn = document.getElementById("flipBtn");
const resSel = document.getElementById("resSel");
const audioBtn = document.getElementById("audioBtn");
const mirrorBtn = document.getElementById("mirrorBtn");

let stream = null;
let facing = "environment";
let withAudio = false;
let wakeLock = null;
let pollTimer = null;
let running = false;
const peers = new Map();

function setBadge(txt, cls) {
  statusBadge.textContent = txt;
  statusBadge.className = "badge" + (cls ? " " + cls : "");
}

function getConstraints() {
  const v = resSel.value;
  const w = v.startsWith("1080") ? 1920 : 1280;
  const h = v.startsWith("1080") ? 1080 : 720;
  const fps = v.endsWith("60") ? 60 : 30;
  return {
    video: { facingMode: { ideal: facing }, width: { ideal: w }, height: { ideal: h }, frameRate: { ideal: fps } },
    audio: withAudio
  };
}

async function acquireWakeLock() {
  try {
    if ("wakeLock" in navigator) wakeLock = await navigator.wakeLock.request("screen");
  } catch {}
}

function updateLiveBadge() {
  if (!running) { setBadge("Standby", ""); return; }
  const activeCount = Array.from(peers.values()).filter(p => p.connectionState === "connected" || p.iceConnectionState === "connected").length;
  if (activeCount > 0) setBadge("ON AIR (" + activeCount + ")", "live");
  else setBadge("Ready · Wi-Fi", "ok");
}

async function postJson(url, body) {
  const res = await fetch(url, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
  if (!res.ok) throw new Error("HTTP " + res.status);
  return res.json().catch(() => ({}));
}

function closePeer(viewerId) {
  const pc = peers.get(viewerId);
  if (pc) {
    try { pc.close(); } catch {}
    peers.delete(viewerId);
    updateLiveBadge();
  }
}

async function createOfferForViewer(viewerId) {
  closePeer(viewerId);
  if (!stream) return;
  const pc = new RTCPeerConnection({ iceServers: [] });
  peers.set(viewerId, pc);
  for (const track of stream.getTracks()) pc.addTrack(track, stream);

  pc.onicecandidate = (ev) => {
    if (ev.candidate) {
      postJson("/api/phone-cam/signal", {
        slot, pin, from: "phone", viewerId, kind: "ice", payload: JSON.stringify(ev.candidate)
      }).catch(() => {});
    }
  };
  pc.onconnectionstatechange = () => {
    updateLiveBadge();
    if (pc.connectionState === "failed" || pc.connectionState === "closed") closePeer(viewerId);
  };
  pc.oniceconnectionstatechange = updateLiveBadge;

  const offer = await pc.createOffer();
  await pc.setLocalDescription(offer);
  await postJson("/api/phone-cam/signal", {
    slot, pin, from: "phone", viewerId, kind: "offer", payload: JSON.stringify(offer)
  });
}

async function handleMessage(msg) {
  const vid = msg.viewerId || "";
  if (msg.kind === "viewer_join") {
    await createOfferForViewer(vid);
  } else if (msg.kind === "viewer_leave") {
    closePeer(vid);
  } else if (msg.kind === "answer") {
    const pc = peers.get(vid);
    if (pc) await pc.setRemoteDescription(new RTCSessionDescription(JSON.parse(msg.payload)));
  } else if (msg.kind === "ice") {
    const pc = peers.get(vid);
    if (pc) await pc.addIceCandidate(new RTCIceCandidate(JSON.parse(msg.payload))).catch(() => {});
  }
}

async function pollLoop() {
  if (!running) return;
  try {
    const track = stream && stream.getVideoTracks()[0];
    const st = track && track.getSettings ? track.getSettings() : {};
    const q = new URLSearchParams({
      slot, pin, name: label,
      w: String(st.width || 0), h: String(st.height || 0), fps: String(Math.round(st.frameRate || 30))
    });
    const res = await fetch("/api/phone-cam/phone-poll?" + q.toString(), { cache: "no-store" });
    if (res.ok) {
      const data = await res.json();
      for (const m of (data.messages || [])) await handleMessage(m).catch(() => {});
    }
  } catch {}
  if (running) pollTimer = setTimeout(pollLoop, 320);
}

async function startCamera() {
  errBox.textContent = "";
  if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
    errBox.textContent = "Browser tidak mengizinkan kamera. Pastikan halaman dibuka lewat HTTPS.";
    return;
  }
  try {
    if (stream) stream.getTracks().forEach(t => t.stop());
    stream = await navigator.mediaDevices.getUserMedia(getConstraints());
    preview.srcObject = stream;
    await preview.play().catch(() => {});
    overlay.classList.add("hidden");
    stopBtn.style.display = "";
    running = true;
    await acquireWakeLock();
    updateLiveBadge();
    for (const [vid, pc] of peers.entries()) {
      const senders = pc.getSenders();
      for (const track of stream.getTracks()) {
        const match = senders.find(s => s.track && s.track.kind === track.kind);
        if (match) await match.replaceTrack(track).catch(() => {});
      }
    }
    if (!pollTimer) pollLoop();
  } catch (e) {
    errBox.textContent = "Gagal membuka kamera: " + (e && e.message ? e.message : String(e));
  }
}

function stopCamera() {
  running = false;
  if (pollTimer) { clearTimeout(pollTimer); pollTimer = null; }
  for (const vid of Array.from(peers.keys())) closePeer(vid);
  if (stream) { stream.getTracks().forEach(t => t.stop()); stream = null; }
  if (wakeLock) { try { wakeLock.release(); } catch {} wakeLock = null; }
  preview.srcObject = null;
  overlay.classList.remove("hidden");
  stopBtn.style.display = "none";
  setBadge("Standby", "");
  postJson("/api/phone-cam/disconnect", { slot, pin }).catch(() => {});
}

startBtn.onclick = startCamera;
stopBtn.onclick = stopCamera;
flipBtn.onclick = () => { facing = facing === "environment" ? "user" : "environment"; if (running) startCamera(); };
resSel.onchange = () => { if (running) startCamera(); };
audioBtn.onclick = () => {
  withAudio = !withAudio;
  audioBtn.textContent = withAudio ? "Audio: On" : "Audio: Off";
  audioBtn.classList.toggle("active", withAudio);
  if (running) startCamera();
};
mirrorBtn.onclick = () => {
  const on = preview.classList.toggle("mirror");
  mirrorBtn.classList.toggle("active", on);
};
document.addEventListener("visibilitychange", () => { if (document.visibilityState === "visible" && running) acquireWakeLock(); });
window.addEventListener("pagehide", () => { if (running) navigator.sendBeacon("/api/phone-cam/disconnect", JSON.stringify({ slot, pin })); });
</script>
</body>
</html>
"#;
