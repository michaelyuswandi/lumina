use serde::Serialize;

use super::models::{ElementKind, PresentationItem, ProjectionSnapshot, ScheduleEntry};
use super::projection::{build_snapshot, AppState};
use super::song_search_norm::{clean_list_line, normalize_tokens};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongMatchCandidate {
    pub item_id: String,
    pub title: String,
    pub kind: String,
    pub slide_count: usize,
    pub score: u32,
    pub matched_in: String,
    pub matched_snippet: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleListMatchLine {
    pub line_index: usize,
    pub raw_line: String,
    pub cleaned_query: String,
    pub candidates: Vec<SongMatchCandidate>,
}

fn edit_distance(a: &str, b: &str) -> usize {
    let ab: Vec<char> = a.chars().collect();
    let bb: Vec<char> = b.chars().collect();
    if ab.is_empty() { return bb.len(); }
    if bb.is_empty() { return ab.len(); }
    let mut prev: Vec<usize> = (0..=bb.len()).collect();
    let mut curr = vec![0usize; bb.len() + 1];
    for (i, ca) in ab.iter().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in bb.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (curr[j] + 1).min(prev[j + 1] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[bb.len()]
}

fn token_similarity(a: &str, b: &str) -> f32 {
    if a == b { return 1.0; }
    let min_len = a.chars().count().min(b.chars().count());
    let max_len = a.chars().count().max(b.chars().count());
    if min_len >= 3 && (b.starts_with(a) || a.starts_with(b)) {
        let ratio = min_len as f32 / max_len as f32;
        if ratio >= 0.55 {
            return 0.78 + 0.17 * ratio;
        }
    }
    if max_len <= 2 { return 0.0; }
    let dist = edit_distance(a, b);
    if (dist == 1 && max_len >= 3) || (dist == 2 && max_len >= 6) {
        return (1.0 - (dist as f32 / max_len as f32) * 0.9).max(0.62);
    }
    0.0
}

fn coverage(query: &[String], target: &[String]) -> (f32, usize) {
    if query.is_empty() || target.is_empty() {
        return (0.0, 0);
    }
    let mut sum = 0.0f32;
    let mut strong_hits = 0usize;
    for qt in query {
        let best = target.iter().map(|tt| token_similarity(qt, tt)).fold(0.0f32, f32::max);
        sum += best;
        if best >= 0.75 {
            strong_hits += 1;
        }
    }
    (sum / query.len() as f32, strong_hits)
}

fn extract_lyric_lines(item: &PresentationItem) -> Vec<String> {
    let mut lines = Vec::new();
    for s in &item.slides {
        for l in s.lines.lines() {
            let t = l.trim();
            if !t.is_empty() { lines.push(t.to_string()); }
        }
        for el in &s.elements {
            if el.kind == ElementKind::Text {
                for l in el.text.lines() {
                    let t = l.trim();
                    if !t.is_empty() { lines.push(t.to_string()); }
                }
            }
        }
    }
    lines
}

fn score_item(item: &PresentationItem, q_tokens: &[String], q_norm: &str) -> Option<SongMatchCandidate> {
    let t_tokens = normalize_tokens(&item.title);
    let t_norm = t_tokens.join(" ");
    let (q_in_t_cov, t_hits) = coverage(q_tokens, &t_tokens);
    let (t_in_q_cov, _) = coverage(&t_tokens, q_tokens);

    let mut title_score = q_in_t_cov * 76.0;
    if !t_norm.is_empty() && !q_norm.is_empty() {
        if t_norm == q_norm {
            title_score = 100.0;
        } else if t_norm.contains(q_norm) {
            title_score = title_score.max(if q_tokens.len() >= 2 { 92.0 } else { 84.0 });
        } else if q_norm.contains(&t_norm) && t_tokens.len() >= 2 {
            title_score = title_score.max(88.0);
        } else if t_tokens.len() >= 2 && t_in_q_cov >= 0.85 && t_hits >= 2 {
            title_score = title_score.max(82.0);
        }
    }
    if q_tokens.len() >= 2 && t_hits >= 2 {
        title_score = (title_score + 8.0).min(100.0);
    }

    let lyric_lines = extract_lyric_lines(item);
    let mut best_line_score = 0.0f32;
    let mut best_snippet: Option<String> = None;
    let mut all_lyric_tokens = Vec::new();
    for line in &lyric_lines {
        let lt = normalize_tokens(line);
        if lt.is_empty() { continue; }
        let l_norm = lt.join(" ");
        let (cov, hits) = coverage(q_tokens, &lt);
        let mut ls = cov * 74.0;
        if !q_norm.is_empty() && l_norm.contains(q_norm) {
            ls = ls.max(if q_tokens.len() >= 2 { 90.0 } else { 72.0 });
        } else if q_tokens.len() >= 2 && hits >= 2 && l_norm.len() >= 4 {
            let (_, rev_hits) = coverage(&lt, q_tokens);
            if rev_hits * 2 >= lt.len() {
                ls = (ls + 8.0).min(90.0);
            }
        }
        if ls > best_line_score {
            best_line_score = ls;
            best_snippet = Some(line.clone());
        }
        if all_lyric_tokens.len() < 400 {
            all_lyric_tokens.extend(lt);
        }
    }
    let (all_cov, _) = coverage(q_tokens, &all_lyric_tokens);
    let lyrics_score = best_line_score.max(all_cov * 66.0);

    let title_ok = title_score >= 42.0;
    let lyrics_ok = lyrics_score >= 42.0;
    let final_score = title_score.max(lyrics_score * 0.96).min(100.0);
    if final_score < 38.0 {
        return None;
    }

    let matched_in = match (title_ok && title_score >= 52.0, lyrics_ok && lyrics_score >= 52.0) {
        (true, true) => "title+lyrics",
        (true, false) => "title",
        (false, true) => "lyrics",
        (false, false) => if title_score >= lyrics_score { "title" } else { "lyrics" },
    };
    let snippet = if matched_in != "title" { best_snippet } else { lyric_lines.first().cloned() };

    Some(SongMatchCandidate {
        item_id: item.id.clone(),
        title: item.title.clone(),
        kind: item.kind.clone(),
        slide_count: item.slides.len(),
        score: final_score.round() as u32,
        matched_in: matched_in.to_string(),
        matched_snippet: snippet,
    })
}

pub fn search_library_items(items: &[PresentationItem], query: &str, limit: usize) -> Vec<SongMatchCandidate> {
    let cleaned = clean_list_line(query);
    let q_tokens = normalize_tokens(&cleaned);
    if q_tokens.is_empty() {
        return Vec::new();
    }
    let q_norm = q_tokens.join(" ");
    let mut matches: Vec<SongMatchCandidate> = items
        .iter()
        .filter_map(|item| score_item(item, &q_tokens, &q_norm))
        .collect();
    matches.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| (b.kind == "song").cmp(&(a.kind == "song")))
            .then_with(|| a.title.len().cmp(&b.title.len()))
            .then_with(|| a.title.cmp(&b.title))
    });
    matches.truncate(limit.clamp(1, 30));
    matches
}

impl AppState {
    pub fn smart_search_items(&self, query: &str, limit: usize) -> Result<Vec<SongMatchCandidate>, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(search_library_items(&data.library, query, limit))
    }

    pub fn match_schedule_list(&self, raw_text: &str, limit_per_line: usize) -> Result<Vec<ScheduleListMatchLine>, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let mut results = Vec::new();
        for (idx, raw) in raw_text.lines().enumerate() {
            let trimmed = raw.trim();
            if trimmed.is_empty() { continue; }
            let cleaned = clean_list_line(trimmed);
            if cleaned.is_empty() { continue; }
            let candidates = search_library_items(&data.library, &cleaned, limit_per_line);
            results.push(ScheduleListMatchLine {
                line_index: idx,
                raw_line: trimmed.to_string(),
                cleaned_query: cleaned,
                candidates,
            });
        }
        Ok(results)
    }

    pub fn add_many_to_schedule(&self, item_ids: Vec<String>, index: Option<usize>) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut pos = index.map(|i| i.min(data.schedule.len())).unwrap_or(data.schedule.len());
        for item_id in item_ids {
            if !data.library.iter().any(|i| i.id == item_id) { continue; }
            data.next_seq += 1;
            let entry = ScheduleEntry {
                entry_id: format!("sch-{}", data.next_seq),
                item_id,
                inline_item: None,
                section_header: None,
                section_color: None,
                on_live_prop_actions: Vec::new(),
            };
            data.schedule.insert(pos, entry);
            pos += 1;
        }
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }
}
