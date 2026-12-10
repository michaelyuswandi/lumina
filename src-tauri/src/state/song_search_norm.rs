const SLOT_PREFIXES: &[&str] = &[
    "opening", "pembukaan", "pujian", "penyembahan", "worship", "praise",
    "respon", "response", "persembahan", "offering", "penutup", "closing",
    "lagu", "song", "intro", "firman", "komuni", "perjamuan", "altar call",
];

pub fn clean_list_line(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    loop {
        let prev = s.clone();
        s = s.trim_start().to_string();
        if let Some(rest) = s
            .strip_prefix("- ")
            .or_else(|| s.strip_prefix("* "))
            .or_else(|| s.strip_prefix("• "))
        {
            s = rest.trim_start().to_string();
        }
        for (open, close) in [('(', ')'), ('[', ']')] {
            if let Some(after_open) = s.strip_prefix(open) {
                if let Some(end) = after_open.find(close) {
                    if end > 0 && end <= 4 && after_open[..end].chars().all(|c| c.is_ascii_digit()) {
                        s = after_open[end + 1..]
                            .trim_start_matches(['.', ')', '-', ':', ' '])
                            .to_string();
                    }
                }
            }
        }
        let digit_len = s.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digit_len > 0 && digit_len <= 3 {
            let after = s[digit_len..].trim_start();
            if let Some(rest) = after
                .strip_prefix('.')
                .or_else(|| after.strip_prefix(')'))
                .or_else(|| after.strip_prefix(':'))
                .or_else(|| after.strip_prefix('-'))
            {
                if !rest.trim().is_empty() {
                    s = rest.trim_start().to_string();
                }
            }
        }
        if s == prev {
            break;
        }
    }
    if let Some((head, tail)) = s.split_once(':') {
        let h_low = head.trim().to_ascii_lowercase();
        let h_base = h_low.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ');
        if h_low.len() <= 22 && SLOT_PREFIXES.iter().any(|p| h_low == *p || h_base == *p) && !tail.trim().is_empty() {
            s = tail.trim().to_string();
        }
    }
    strip_trailing_key_note(&s)
}

fn strip_trailing_key_note(input: &str) -> String {
    let mut s = input.trim().to_string();
    for (open, close) in [('(', ')'), ('[', ']')] {
        if s.ends_with(close) {
            if let Some(idx) = s.rfind(open) {
                let inner = s[idx + 1..s.len() - 1].trim().to_ascii_lowercase();
                let is_key = inner.starts_with("do=")
                    || inner.starts_with("do =")
                    || inner.starts_with("key=")
                    || inner.starts_with("key:")
                    || (inner.len() <= 4 && inner.chars().next().is_some_and(|c| ('a'..='g').contains(&c)));
                if is_key {
                    s = s[..idx].trim().to_string();
                }
            }
        }
    }
    let low = s.to_ascii_lowercase();
    for marker in [" - do=", " - do =", " do=", " do ="] {
        if let Some(idx) = low.rfind(marker) {
            if idx > 3 {
                s = s[..idx].trim().to_string();
                break;
            }
        }
    }
    s
}

fn canonical_token(tok: &str) -> &str {
    match tok {
        "utk" => "untuk",
        "yg" => "yang",
        "dg" | "dgn" => "dengan",
        "krn" => "karena",
        "kpd" => "kepada",
        "dr" | "dri" => "dari",
        "dlm" => "dalam",
        "pd" => "pada",
        "tdk" | "tak" | "gk" | "gak" => "tidak",
        "sdh" => "sudah",
        "blm" => "belum",
        "jg" => "juga",
        "lg" | "lgi" => "lagi",
        "sll" | "sllu" => "selalu",
        "slamat" | "slmt" => "selamat",
        "sorga" | "srga" => "surga",
        "trima" | "trm" => "terima",
        "ksih" | "ksh" => "kasih",
        "smua" | "smw" => "semua",
        "bsm" | "brsama" => "bersama",
        "skrg" | "skg" => "sekarang",
        "kmu" | "km" => "kamu",
        "kta" | "kt" => "kita",
        "mrk" => "mereka",
        "bpk" => "bapa",
        "haleluyah" | "aleluya" | "aleluyah" | "hallelujah" => "haleluya",
        _ => tok,
    }
}

pub fn normalize_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
        if raw.is_empty() {
            continue;
        }
        let stem = if raw.len() >= 3 && raw.ends_with('2') && raw[..raw.len() - 1].chars().any(|c| c.is_alphabetic()) {
            &raw[..raw.len() - 1]
        } else {
            raw
        };
        let canon = canonical_token(stem);
        if !canon.is_empty() {
            out.push(canon.to_string());
        }
    }
    out
}
