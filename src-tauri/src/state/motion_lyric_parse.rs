use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedMotionMeta {
    pub label: String,
    pub group_label: Option<String>,
    pub group_color: Option<String>,
    pub should_loop: bool,
}

/// Natural numeric-aware comparison so `02_V1` sorts before `10_C1`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();
    loop {
        match (ai.peek(), bi.peek()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(&ac), Some(&bc)) if ac.is_ascii_digit() && bc.is_ascii_digit() => {
                let mut an = String::new();
                while let Some(&c) = ai.peek() {
                    if c.is_ascii_digit() { an.push(c); ai.next(); } else { break; }
                }
                let mut bn = String::new();
                while let Some(&c) = bi.peek() {
                    if c.is_ascii_digit() { bn.push(c); bi.next(); } else { break; }
                }
                let ord = an.parse::<u64>().unwrap_or(0)
                    .cmp(&bn.parse::<u64>().unwrap_or(0))
                    .then_with(|| an.len().cmp(&bn.len()));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(&ac), Some(&bc)) => {
                let ord = ac.to_ascii_lowercase().cmp(&bc.to_ascii_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
                ai.next();
                bi.next();
            }
        }
    }
}

pub fn detect_section_from_filename(stem: &str, index: usize) -> DetectedMotionMeta {
    let lower = stem.to_ascii_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();

    let has = |keys: &[&str]| tokens.iter().any(|t| keys.iter().any(|k| t == k || t.starts_with(k)));
    let clean_label = stem
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let label = if clean_label.is_empty() {
        format!("Slide {}", index + 1)
    } else {
        clean_label
    };

    if has(&["prechorus", "pre", "pc"]) {
        return DetectedMotionMeta { label, group_label: Some("Pre-Chorus".into()), group_color: Some("#eab308".into()), should_loop: false };
    }
    if has(&["chorus", "reff", "ref", "c1", "c2", "gloria", "haleluya", "loop"]) {
        return DetectedMotionMeta { label, group_label: Some("Chorus".into()), group_color: Some("#ec4899".into()), should_loop: true };
    }
    if has(&["bridge", "br", "b1", "b2"]) {
        return DetectedMotionMeta { label, group_label: Some("Bridge".into()), group_color: Some("#f97316".into()), should_loop: false };
    }
    if has(&["tag", "outro", "ending", "coda"]) {
        return DetectedMotionMeta { label, group_label: Some("Tag".into()), group_color: Some("#10b981".into()), should_loop: false };
    }
    if has(&["intro", "inst", "instrumental"]) {
        return DetectedMotionMeta { label, group_label: Some("Intro".into()), group_color: Some("#6366f1".into()), should_loop: true };
    }
    if has(&["verse", "bait", "v1", "v2", "v3", "v4"]) {
        let vnum = tokens
            .iter()
            .find_map(|t| t.strip_prefix('v').and_then(|n| n.parse::<u8>().ok()))
            .unwrap_or(1);
        let color = if vnum % 2 == 0 { "#8b5cf6" } else { "#3b82f6" };
        return DetectedMotionMeta { label, group_label: Some(format!("Verse {vnum}")), group_color: Some(color.into()), should_loop: false };
    }

    DetectedMotionMeta { label, group_label: Some("Verse 1".into()), group_color: Some("#3b82f6".into()), should_loop: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_motion_lyric_filenames_naturally_and_detects_sections() {
        let mut names = vec!["10_C1_Gloria.mov", "2_V1_DariPulau.mov", "1_V1_Intro.mov"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, vec!["1_V1_Intro.mov", "2_V1_DariPulau.mov", "10_C1_Gloria.mov"]);

        let c = detect_section_from_filename("05_GLORIA_C1_01", 4);
        assert_eq!(c.group_label.as_deref(), Some("Chorus"));
        assert!(c.should_loop);

        let v2 = detect_section_from_filename("07_V2_TinggiTinggi", 6);
        assert_eq!(v2.group_label.as_deref(), Some("Verse 2"));
        assert!(!v2.should_loop);
    }
}
