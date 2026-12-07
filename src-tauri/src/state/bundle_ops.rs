use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::audio_models::{AudioPlaylist, AudioTrackMeta};
use super::audio_ops::{persist_audio_deck, persist_audio_meta, persist_audio_playlists};
use super::bundle_zip::{ZipReader, ZipWriter};
use super::models::{
    MediaAsset, PresentationItem, PresentationTemplate, ProjectionSnapshot, PropItem,
    ScheduleEntry, SlideTheme,
};
use super::projection::{build_snapshot, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BundledMedia {
    asset: MediaAsset,
    archive_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BundledEphemeral {
    ref_id: String,
    archive_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServiceBundleManifest {
    version: u32,
    exported_at_ms: u64,
    schedule: Vec<ScheduleEntry>,
    items: Vec<PresentationItem>,
    templates: Vec<PresentationTemplate>,
    media: Vec<BundledMedia>,
    ephemeral_files: Vec<BundledEphemeral>,
    global_bg_media_id: Option<String>,
    logo_media_id: Option<String>,
    active_template_id: Option<String>,
    theme: SlideTheme,
    #[serde(default)]
    audio_queue: Vec<String>,
    #[serde(default)]
    audio_playlists: Vec<AudioPlaylist>,
    #[serde(default)]
    audio_meta: HashMap<String, AudioTrackMeta>,
    #[serde(default)]
    props: Vec<PropItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleExportReport {
    pub items_count: usize,
    pub media_count: usize,
    pub ephemeral_count: usize,
    pub missing_media_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleImportReport {
    pub items_imported: usize,
    pub media_imported: usize,
    pub ephemeral_imported: usize,
    pub snapshot: ProjectionSnapshot,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn safe_seg(s: &str) -> bool {
    !s.is_empty() && s.len() <= 96 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.') && !s.contains("..")
}
fn sanitize_name(raw: &str) -> String {
    let c: String = raw.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' }).take(64).collect();
    if c.is_empty() { "file".into() } else { c }
}

fn collect_ref(opt: Option<&str>, media_ids: &mut HashSet<String>, eph_refs: &mut HashSet<String>) {
    let Some(id) = opt else { return };
    if let Some(sub) = id.strip_prefix("eph/") {
        eph_refs.insert(format!("eph/{sub}"));
    } else if let Some(sub) = id.strip_prefix("deck/") {
        eph_refs.insert(format!("deck/{sub}"));
    } else if !id.is_empty() {
        media_ids.insert(id.to_string());
    }
}

fn collect_item_refs(item: &PresentationItem, media_ids: &mut HashSet<String>, eph_refs: &mut HashSet<String>, tpl_ids: &mut HashSet<String>) {
    collect_ref(item.background_media_id.as_deref(), media_ids, eph_refs);
    collect_ref(item.clip_media_id.as_deref(), media_ids, eph_refs);
    collect_ref(item.audio_media_id.as_deref(), media_ids, eph_refs);
    if let Some(tid) = item.template_id.as_deref() { tpl_ids.insert(tid.to_string()); }
    for s in &item.slides {
        collect_ref(s.background_media_id.as_deref(), media_ids, eph_refs);
        for el in &s.elements { collect_ref(el.media_id.as_deref(), media_ids, eph_refs); }
    }
}

impl AppState {
    pub fn export_service_bundle(&self, file_path: &str) -> Result<BundleExportReport, String> {
        let (schedule, items, templates, assets, eph_subs, global_bg, logo_id, active_tpl, theme, audio_queue, audio_playlists, audio_meta, props) = {
            let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
            let mut item_ids = HashSet::new();
            let mut media_ids = HashSet::new();
            let mut eph_refs = HashSet::new();
            let mut tpl_ids = HashSet::new();
            if !data.active_template_id.is_empty() { tpl_ids.insert(data.active_template_id.clone()); }
            collect_ref(data.global_bg_media_id.as_deref(), &mut media_ids, &mut eph_refs);
            collect_ref(data.logo_media_id.as_deref(), &mut media_ids, &mut eph_refs);
            for aid in &data.audio_deck.queue { collect_ref(Some(aid.as_str()), &mut media_ids, &mut eph_refs); }
            for pl in &data.audio_playlists { for aid in &pl.track_ids { collect_ref(Some(aid.as_str()), &mut media_ids, &mut eph_refs); } }
            for prop in &data.props {
                for el in &prop.elements { collect_ref(el.media_id.as_deref(), &mut media_ids, &mut eph_refs); }
            }
            for entry in &data.schedule {
                if entry.section_header.is_some() { continue; }
                if let Some(inline) = &entry.inline_item { collect_item_refs(inline, &mut media_ids, &mut eph_refs, &mut tpl_ids); }
                else { item_ids.insert(entry.item_id.clone()); }
            }
            let items: Vec<PresentationItem> = data.library.iter().filter(|i| item_ids.contains(&i.id)).cloned().collect();
            for item in &items { collect_item_refs(item, &mut media_ids, &mut eph_refs, &mut tpl_ids); }
            let templates: Vec<PresentationTemplate> = data.templates.iter().filter(|t| tpl_ids.contains(&t.id)).cloned().collect();
            for t in &templates { collect_ref(t.background_media_id.as_deref(), &mut media_ids, &mut eph_refs); }
            let assets: Vec<MediaAsset> = data.media.iter().filter(|m| media_ids.contains(&m.id)).cloned().collect();
            let eph_subs: Vec<String> = eph_refs.into_iter().collect();
            (
                data.schedule.clone(), items, templates, assets, eph_subs,
                data.global_bg_media_id.clone(), data.logo_media_id.clone(),
                Some(data.active_template_id.clone()), data.theme.clone(),
                data.audio_deck.queue.clone(), data.audio_playlists.clone(), data.audio_meta.clone(),
                data.props.clone(),
            )
        };

        let mut zip = ZipWriter::create(Path::new(file_path))?;
        let mut bundled_media = Vec::new();
        let mut missing_media_count = 0usize;
        for (idx, asset) in assets.into_iter().enumerate() {
            if asset.path.starts_with("live://") {
                continue;
            }
            let src = Path::new(&asset.path);
            if !src.is_file() {
                missing_media_count += 1;
                continue;
            }
            let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("bin");
            let archive_path = format!("media/{idx:03}_{}.{ext}", sanitize_name(&asset.id));
            zip.add_stored_file(&archive_path, src)?;
            bundled_media.push(BundledMedia { asset, archive_path });
        }

        let mut bundled_eph = Vec::new();
        for ref_id in eph_subs {
            if let Some(sub) = ref_id.strip_prefix("eph/") {
                if let Some(src) = self.ephemeral_file(sub) {
                    let archive_path = format!("ephemeral/{sub}");
                    zip.add_stored_file(&archive_path, &src)?;
                    bundled_eph.push(BundledEphemeral { ref_id, archive_path });
                }
            } else if let Some(sub) = ref_id.strip_prefix("deck/") {
                if let Some(src) = self.deck_media_file(sub) {
                    let archive_path = format!("deck_media/{sub}");
                    zip.add_stored_file(&archive_path, &src)?;
                    bundled_eph.push(BundledEphemeral { ref_id, archive_path });
                }
            }
        }

        let items_count = schedule.len();
        let media_count = bundled_media.len();
        let ephemeral_count = bundled_eph.len();
        let manifest = ServiceBundleManifest {
            version: 1, exported_at_ms: now_ms(), schedule, items, templates,
            media: bundled_media, ephemeral_files: bundled_eph,
            global_bg_media_id: global_bg, logo_media_id: logo_id,
            active_template_id: active_tpl, theme,
            audio_queue, audio_playlists, audio_meta, props,
        };
        let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
        zip.add_deflated_bytes("manifest.json", &manifest_bytes)?;
        let total_bytes = zip.finish()?;
        Ok(BundleExportReport { items_count, media_count, ephemeral_count, missing_media_count, total_bytes })
    }

    pub fn import_service_bundle(&self, file_path: &str) -> Result<BundleImportReport, String> {
        let mut reader = ZipReader::open(Path::new(file_path))?;
        let raw_manifest = reader.read_entry_bytes("manifest.json")?;
        let manifest: ServiceBundleManifest =
            serde_json::from_slice(&raw_manifest).map_err(|e| format!("Invalid bundle manifest: {e}"))?;

        let mut ephemeral_imported = 0usize;
        for eph in &manifest.ephemeral_files {
            let (base_opt, sub_opt) = if let Some(sub) = eph.ref_id.strip_prefix("eph/") { (self.ephemeral_dir.as_deref(), Some(sub)) }
                else if let Some(sub) = eph.ref_id.strip_prefix("deck/") { (self.deck_media_dir.as_deref(), Some(sub)) }
                else { (None, None) };
            let (Some(base), Some(sub)) = (base_opt, sub_opt) else { continue };
            let Some((deck_id, fname)) = sub.split_once('/') else { continue };
            if !safe_seg(deck_id) || !safe_seg(fname) || fname.contains('/') { continue; }
            if reader.extract_entry_to_file(&eph.archive_path, &base.join(deck_id).join(fname)).is_ok() { ephemeral_imported += 1; }
        }

        let tmp_dir = std::env::temp_dir().join(format!("lumina-imp-{}-{}", std::process::id(), now_ms()));
        let _ = fs::create_dir_all(&tmp_dir);
        let mut imported_assets = Vec::new();
        for (idx, bm) in manifest.media.into_iter().enumerate() {
            let ext = Path::new(&bm.archive_path).extension().and_then(|e| e.to_str()).unwrap_or("bin");
            let staged = tmp_dir.join(format!("{idx:03}_{}.{ext}", sanitize_name(&bm.asset.name)));
            if reader.extract_entry_to_file(&bm.archive_path, &staged).is_err() { continue; }
            let (stored_path, managed_copy, content_hash) = crate::media::storage::store_media_file(&staged, self.media_dir.as_deref(), true)?;
            let mut asset = bm.asset;
            asset.path = stored_path; asset.managed_copy = managed_copy;
            asset.content_hash = content_hash.or(asset.content_hash); asset.file_exists = true; asset.has_thumbnail = false;
            imported_assets.push(asset);
        }
        let _ = fs::remove_dir_all(&tmp_dir);

        let media_imported = imported_assets.len();
        let items_imported = manifest.items.len();
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        for tpl in manifest.templates {
            if let Some(pos) = data.templates.iter().position(|t| t.id == tpl.id) { data.templates[pos] = tpl.clone(); } else { data.templates.push(tpl.clone()); }
            if let Some(db) = &self.db { let _ = db.save_template(&tpl); }
        }
        for asset in imported_assets {
            if let Some(pos) = data.media.iter().position(|m| m.id == asset.id) { if !Path::new(&data.media[pos].path).is_file() { data.media[pos] = asset.clone(); } } else { data.media.insert(0, asset.clone()); }
            if let Some(db) = &self.db { let _ = db.save_media(&asset); }
        }
        for item in &manifest.items {
            if let Some(pos) = data.library.iter().position(|i| i.id == item.id) { data.library[pos] = item.clone(); } else { data.library.push(item.clone()); }
        }
        if let Some(db) = &self.db { if !manifest.items.is_empty() { let _ = db.save_items_bulk(&manifest.items); } }
        if data.global_bg_media_id.is_none() { data.global_bg_media_id = manifest.global_bg_media_id; }
        data.schedule = manifest.schedule;
        data.preview_item_id = data.schedule.first().map(|e| e.item_id.clone());
        data.preview_slide_index = 0;
        if !manifest.audio_queue.is_empty() {
            data.audio_deck.queue = manifest.audio_queue;
            data.audio_deck.queue_index = 0;
            data.audio_deck.track_id = data.audio_deck.queue.first().cloned();
            data.audio_deck.playing = false;
            persist_audio_deck(self.db.as_ref(), &data.audio_deck);
        }
        for pl in manifest.audio_playlists { if !data.audio_playlists.iter().any(|p| p.id == pl.id) { data.audio_playlists.push(pl); } }
        for (k, v) in manifest.audio_meta { data.audio_meta.entry(k).or_insert(v); }
        for prop in manifest.props {
            if !data.props.iter().any(|p| p.id == prop.id) { data.props.push(prop); }
        }
        if let Some(db) = &self.db { let _ = db.save_props(&data.props); }
        persist_audio_playlists(self.db.as_ref(), &data.audio_playlists);
        persist_audio_meta(self.db.as_ref(), &data.audio_meta);
        if let Some(db) = &self.db { let _ = db.save_schedule(&data.schedule); }
        let snapshot = build_snapshot(&data);
        Ok(BundleImportReport { items_imported, media_imported, ephemeral_imported, snapshot })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_export_and_import_roundtrip() {
        let base = std::env::temp_dir().join(format!("lumina-bndl-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let src_media = base.join("src_media");
        let dst_media = base.join("dst_media");
        fs::create_dir_all(&src_media).unwrap();
        let img = base.join("bg.png");
        fs::write(&img, b"\x89PNG\r\n\x1a\nFAKEPNGDATA123456").unwrap();

        let src_state = AppState::new_with_media_dir(None, Some(src_media));
        let snap = src_state.import_media_paths(vec![img.to_string_lossy().to_string()], None).unwrap();
        let mid = snap.media[0].id.clone();
        let song_id = snap.library[0].id.clone();
        src_state.set_background_media(Some(mid.clone()), Some(song_id.clone()), None).unwrap();
        src_state.add_to_schedule(song_id.clone()).unwrap();

        let bundle_path = base.join("sunday.lumina");
        let rep = src_state.export_service_bundle(bundle_path.to_str().unwrap()).unwrap();
        assert!(rep.items_count >= 1);
        assert_eq!(rep.media_count, 1);

        let dst_state = AppState::new_with_media_dir(None, Some(dst_media));
        let imp = dst_state.import_service_bundle(bundle_path.to_str().unwrap()).unwrap();
        assert_eq!(imp.media_imported, 1);
        assert!(imp.snapshot.media.iter().any(|m| m.id == mid && Path::new(&m.path).is_file()));
        assert!(imp.snapshot.schedule.iter().any(|e| e.item_id == song_id));
        let _ = fs::remove_dir_all(&base);
    }
}
