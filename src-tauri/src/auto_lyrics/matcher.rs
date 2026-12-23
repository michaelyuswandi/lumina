use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use super::AutoLyricsConfig;

#[derive(Debug, Clone)]
pub struct SlideCandidate {
    pub index: usize,
    pub label: String,
    pub lines: String,
}

#[derive(Debug, Default)]
pub struct MatcherState {
    pub last_item_id: Option<String>,
    pub last_advance_ms: u64,
    pub manual_override_until_ms: u64,
    pub pending_jump_idx: Option<usize>,
    pub pending_jump_hits: u8,
}

impl MatcherState {
    pub fn record_manual_override(&mut self, duration_ms: u64) {
        self.manual_override_until_ms = now_ms().saturating_add(duration_ms);
        self.pending_jump_idx = None;
        self.pending_jump_hits = 0;
    }

    pub fn reset_for_item(&mut self, item_id: &str) {
        if self.last_item_id.as_deref() != Some(item_id) {
            self.last_item_id = Some(item_id.to_string());
            self.pending_jump_idx = None;
            self.pending_jump_hits = 0;
        }
    }
}

#[derive(Debug, Clone)]
pub struct RawMatchOutcome {
    pub predicted_slide_index: Option<usize>,
    pub confidence: f32,
    pub reason: String,
    pub should_advance: bool,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Normalize Indonesian lyrics & transcripts for singing-tolerant phonetic matching.
pub fn normalize_indonesian(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;
    for ch in input.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // Fold Indonesian phonetic pairs commonly confused during singing.
    let folded = trimmed
        .replace("sy", "s")
        .replace("sh", "s")
        .replace("kh", "k")
        .replace("ny", "n")
        .replace("ng", "n")
        .replace('f', "p")
        .replace('v', "p")
        .replace('z', "s")
        .replace('q', "k");

    // Collapse repeated characters (e.g. elongated singing vowels "kuuu" -> "ku").
    let mut collapsed = String::with_capacity(folded.len());
    let mut last_c: Option<char> = None;
    for c in folded.chars() {
        if Some(c) == last_c && c != ' ' {
            continue;
        }
        collapsed.push(c);
        last_c = Some(c);
    }
    collapsed.trim().to_string()
}

pub fn clean_whisper_hallucinations(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    let mut in_bracket = 0u8;
    let mut in_paren = 0u8;
    for ch in raw.chars() {
        match ch {
            '[' => in_bracket = in_bracket.saturating_add(1),
            ']' => in_bracket = in_bracket.saturating_sub(1),
            '(' => in_paren = in_paren.saturating_add(1),
            ')' => in_paren = in_paren.saturating_sub(1),
            _ if in_bracket == 0 && in_paren == 0 => cleaned.push(ch),
            _ => {}
        }
    }
    let trimmed = cleaned.trim();
    let lower = trimmed.to_ascii_lowercase();
    const HALLUCINATIONS: &[&str] = &[
        "terima kasih",
        "terima kasih.",
        "terima kasih telah menonton",
        "terima kasih sudah menonton",
        "subscribe",
        "subtitles by",
        "musik",
        "music",
        "blank_audio",
        "selamat menikmati",
        "sampai jumpa",
    ];
    for h in HALLUCINATIONS {
        if lower == *h {
            return String::new();
        }
    }
    trimmed.to_string()
}

/// Build a compact initial_prompt from unique words across the active song's slides.
pub fn build_song_prompt(slides: &[SlideCandidate]) -> String {
    let mut seen = HashSet::new();
    let mut words = Vec::new();
    for slide in slides {
        for raw_word in slide.lines.split_whitespace() {
            let clean = raw_word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-');
            if clean.len() < 2 {
                continue;
            }
            let key = clean.to_ascii_lowercase();
            if seen.insert(key) {
                words.push(clean.to_string());
                if words.len() >= 160 {
                    return words.join(" ");
                }
            }
        }
    }
    words.join(" ")
}

fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let m = a_chars.len();
    let n = b_chars.len();
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0usize; n + 1];
    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1)
                .min(curr[j - 1] + 1)
                .min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

fn string_similarity(a: &str, b: &str) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    if a == b {
        return 1.0;
    }
    let max_len = a.chars().count().max(b.chars().count());
    if max_len == 0 {
        return 0.0;
    }
    let dist = levenshtein_distance(a, b);
    1.0 - (dist as f32 / max_len as f32)
}

/// Sliding token-window fuzzy match: checks how well the spoken tail matches a target phrase.
fn best_window_similarity(spoken_tokens: &[&str], target_tokens: &[&str]) -> f32 {
    if spoken_tokens.is_empty() || target_tokens.is_empty() {
        return 0.0;
    }
    let spoken_tail_len = spoken_tokens.len().min(6);
    let spoken_tail = &spoken_tokens[spoken_tokens.len() - spoken_tail_len..];
    let spoken_joined = spoken_tail.join(" ");

    let mut best = 0.0f32;
    let max_win = target_tokens.len().min(spoken_tail_len + 2);
    let min_win = 1.max(spoken_tail_len.saturating_sub(1)).min(target_tokens.len());

    for win in min_win..=max_win {
        for start in 0..=target_tokens.len() - win {
            let candidate = target_tokens[start..start + win].join(" ");
            let score = string_similarity(&spoken_joined, &candidate);
            if score > best {
                best = score;
            }
        }
    }
    best
}

pub fn evaluate_transcript(
    cleaned_transcript: &str,
    slides: &[SlideCandidate],
    current_idx: usize,
    item_id: &str,
    config: &AutoLyricsConfig,
    state: &mut MatcherState,
) -> RawMatchOutcome {
    state.reset_for_item(item_id);

    let norm_spoken = normalize_indonesian(cleaned_transcript);
    let spoken_tokens: Vec<&str> = norm_spoken.split_whitespace().collect();
    if spoken_tokens.len() < 2 || slides.is_empty() || current_idx >= slides.len() {
        return RawMatchOutcome {
            predicted_slide_index: None,
            confidence: 0.0,
            reason: "idle".to_string(),
            should_advance: false,
        };
    }

    let now = now_ms();
    let in_lock = now < state.manual_override_until_ms
        || now.saturating_sub(state.last_advance_ms) < config.cooldown_ms;

    // 1. Check end of current slide for pre-emptive advance to N+1.
    if current_idx + 1 < slides.len() {
        let cur_norm = normalize_indonesian(&slides[current_idx].lines);
        let cur_tokens: Vec<&str> = cur_norm.split_whitespace().collect();
        if cur_tokens.len() >= 2 {
            let tail_start = if cur_tokens.len() == 2 { 0 } else { (cur_tokens.len() * 55) / 100 };
            let tail_tokens = &cur_tokens[tail_start..];
            let preempt_score = best_window_similarity(&spoken_tokens, tail_tokens);
            if preempt_score >= config.preemptive_ratio {
                state.pending_jump_idx = None;
                state.pending_jump_hits = 0;
                let should_advance = !in_lock;
                if should_advance {
                    state.last_advance_ms = now;
                }
                return RawMatchOutcome {
                    predicted_slide_index: Some(current_idx + 1),
                    confidence: preempt_score,
                    reason: "preemptive".to_string(),
                    should_advance,
                };
            }
        }

        // 2. Check start of next slide N+1.
        let next_norm = normalize_indonesian(&slides[current_idx + 1].lines);
        let next_tokens: Vec<&str> = next_norm.split_whitespace().collect();
        if !next_tokens.is_empty() {
            let head_len = next_tokens.len().min(7);
            let next_score = best_window_similarity(&spoken_tokens, &next_tokens[..head_len]);
            if next_score >= config.next_threshold {
                state.pending_jump_idx = None;
                state.pending_jump_hits = 0;
                let should_advance = !in_lock;
                if should_advance {
                    state.last_advance_ms = now;
                }
                return RawMatchOutcome {
                    predicted_slide_index: Some(current_idx + 1),
                    confidence: next_score,
                    reason: "next_slide".to_string(),
                    should_advance,
                };
            }
        }
    }

    // 3. Check section jumps (Chorus / Bridge / Verse / any other slide) with 2-tick confirmation.
    // Prefer nearest forward repeat when two slides (e.g., repeated Chorus) have similar scores.
    let mut best_jump: Option<(usize, f32)> = None;
    for slide in slides {
        if slide.index == current_idx || slide.index == current_idx + 1 {
            continue;
        }
        let s_norm = normalize_indonesian(&slide.lines);
        let s_tokens: Vec<&str> = s_norm.split_whitespace().collect();
        if s_tokens.len() < 2 {
            continue;
        }
        let head_len = s_tokens.len().min(7);
        let score = best_window_similarity(&spoken_tokens, &s_tokens[..head_len]);
        if score >= config.jump_threshold {
            let is_better = match best_jump {
                None => true,
                Some((best_idx, best_score)) => {
                    if (score - best_score).abs() <= 0.05 {
                        let cand_fwd = slide.index > current_idx;
                        let best_fwd = best_idx > current_idx;
                        if cand_fwd != best_fwd {
                            cand_fwd
                        } else {
                            slide.index.abs_diff(current_idx) < best_idx.abs_diff(current_idx)
                        }
                    } else {
                        score > best_score
                    }
                }
            };
            if is_better {
                best_jump = Some((slide.index, score));
            }
        }
    }

    if let Some((jump_idx, score)) = best_jump {
        if state.pending_jump_idx == Some(jump_idx) {
            state.pending_jump_hits = state.pending_jump_hits.saturating_add(1);
        } else {
            state.pending_jump_idx = Some(jump_idx);
            state.pending_jump_hits = 1;
        }
        let confirmed = state.pending_jump_hits >= 2;
        let should_advance = confirmed && !in_lock;
        if should_advance {
            state.last_advance_ms = now;
            state.pending_jump_idx = None;
            state.pending_jump_hits = 0;
        }
        return RawMatchOutcome {
            predicted_slide_index: Some(jump_idx),
            confidence: score,
            reason: if confirmed { "section_jump" } else { "jump_confirming" }.to_string(),
            should_advance,
        };
    }

    state.pending_jump_idx = None;
    state.pending_jump_hits = 0;

    RawMatchOutcome {
        predicted_slide_index: None,
        confidence: 0.0,
        reason: "no_match".to_string(),
        should_advance: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_indonesian_singing_phonetics() {
        assert_eq!(normalize_indonesian("Syukur bagi-Mu Tuhan!"), "sukur bagi mu tuhan");
        assert_eq!(normalize_indonesian("Kuuu sembah Khaaliq"), "ku sembah kalik");
    }

    #[test]
    fn preemptive_advance_on_slide_tail() {
        let slides = vec![
            SlideCandidate {
                index: 0,
                label: "Verse 1".into(),
                lines: "Kau Allah yang setia\nTak pernah tinggalkanku".into(),
            },
            SlideCandidate {
                index: 1,
                label: "Chorus".into(),
                lines: "Kusembah Kau Tuhan\nDengan segenap hati".into(),
            },
        ];
        let cfg = AutoLyricsConfig::default();
        let mut st = MatcherState::default();
        let res = evaluate_transcript("tak pernah tinggalkanku", &slides, 0, "song-1", &cfg, &mut st);
        assert_eq!(res.predicted_slide_index, Some(1));
        assert_eq!(res.reason, "preemptive");
        assert!(res.should_advance);
    }

    #[test]
    fn section_jump_requires_two_ticks() {
        let slides = vec![
            SlideCandidate { index: 0, label: "V1".into(), lines: "Hari ini ku datang menyembah".into() },
            SlideCandidate { index: 1, label: "V2".into(), lines: "Membawa pujian bagi namaMu".into() },
            SlideCandidate { index: 2, label: "Chorus".into(), lines: "Haleluya terpujilah Tuhan selamanya".into() },
        ];
        let cfg = AutoLyricsConfig::default();
        let mut st = MatcherState::default();
        let r1 = evaluate_transcript("haleluya terpujilah tuhan", &slides, 0, "song-2", &cfg, &mut st);
        assert_eq!(r1.predicted_slide_index, Some(2));
        assert!(!r1.should_advance);
        let r2 = evaluate_transcript("haleluya terpujilah tuhan", &slides, 0, "song-2", &cfg, &mut st);
        assert_eq!(r2.predicted_slide_index, Some(2));
        assert!(r2.should_advance);
    }

    #[test]
    fn section_jump_prefers_nearest_forward_chorus() {
        let slides = vec![
            SlideCandidate { index: 0, label: "V1".into(), lines: "Bait pertama lagu pujian".into() },
            SlideCandidate { index: 1, label: "Chorus".into(), lines: "Haleluya terpujilah Tuhan selamanya".into() },
            SlideCandidate { index: 2, label: "V2".into(), lines: "Bait kedua lagu pujian".into() },
            SlideCandidate { index: 3, label: "Bridge".into(), lines: "Sebab Engkau baik bagi kami".into() },
            SlideCandidate { index: 4, label: "Chorus".into(), lines: "Haleluya terpujilah Tuhan selamanya".into() },
        ];
        let cfg = AutoLyricsConfig::default();
        let mut st = MatcherState::default();
        let r = evaluate_transcript("haleluya terpujilah tuhan", &slides, 2, "song-3", &cfg, &mut st);
        assert_eq!(r.predicted_slide_index, Some(4));
    }
}
