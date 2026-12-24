use std::collections::HashSet;

use super::matcher::SlideCandidate;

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
pub fn best_window_similarity(spoken_tokens: &[&str], target_tokens: &[&str]) -> f32 {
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
