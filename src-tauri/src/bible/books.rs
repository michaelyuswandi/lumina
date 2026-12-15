use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BibleVerse {
    pub version: String,
    pub book: String,
    pub book_order: u32,
    pub chapter: u32,
    pub verse: u32,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BibleStatus {
    pub total_verses: usize,
    pub versions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BibleBookInfo {
    pub book: String,
    pub book_order: u32,
    pub chapters: u32,
}

const BOOK_ALIASES: &[(&str, u32, &[&str])] = &[
    ("Kejadian", 1, &["kej", "kejadian", "gen", "genesis", "gn"]),
    ("Keluaran", 2, &["kel", "keluaran", "ex", "exo", "exodus"]),
    ("Imamat", 3, &["ima", "im", "imamat", "lev", "leviticus"]),
    ("Bilangan", 4, &["bil", "bilangan", "num", "numbers"]),
    ("Ulangan", 5, &["ul", "ulangan", "deut", "deuteronomy", "dt"]),
    ("Yosua", 6, &["yos", "yosua", "josh", "joshua"]),
    ("Hakim-hakim", 7, &["hak", "hakim", "judg", "judges"]),
    ("Rut", 8, &["rut", "ruth"]),
    ("1 Samuel", 9, &["1 sam", "1sam", "1 samuel", "1samuel"]),
    ("2 Samuel", 10, &["2 sam", "2sam", "2 samuel", "2samuel"]),
    ("1 Raja-raja", 11, &["1 raj", "1raj", "1 raja", "1 kings", "1kgs"]),
    ("2 Raja-raja", 12, &["2 raj", "2raj", "2 raja", "2 kings", "2kgs"]),
    ("1 Tawarikh", 13, &["1 taw", "1taw", "1 tawarikh", "1 chr", "1 chronicles"]),
    ("2 Tawarikh", 14, &["2 taw", "2taw", "2 tawarikh", "2 chr", "2 chronicles"]),
    ("Ezra", 15, &["ezr", "ezra"]),
    ("Nehemia", 16, &["neh", "nehemia", "nehemiah"]),
    ("Ester", 17, &["est", "ester", "esther"]),
    ("Ayub", 18, &["ayb", "ayub", "job"]),
    ("Mazmur", 19, &["mzm", "maz", "mazmur", "ps", "psa", "psalm", "psalms"]),
    ("Amsal", 20, &["ams", "amsal", "prov", "proverbs", "pr"]),
    ("Pengkhotbah", 21, &["pkh", "pengkhotbah", "eccl", "ecclesiastes"]),
    ("Kidung Agung", 22, &["kid", "kidung", "song", "sos"]),
    ("Yesaya", 23, &["yes", "yesaya", "isa", "isaiah"]),
    ("Yeremia", 24, &["yer", "yeremia", "jer", "jeremiah"]),
    ("Ratapan", 25, &["rat", "ratapan", "lam", "lamentations"]),
    ("Yehezkiel", 26, &["yeh", "yehezkiel", "ezek", "ezekiel"]),
    ("Daniel", 27, &["dan", "daniel"]),
    ("Hosea", 28, &["hos", "hosea"]),
    ("Yoel", 29, &["yoel", "joel"]),
    ("Amos", 30, &["am", "amos"]),
    ("Obaja", 31, &["ob", "obaja", "obadiah"]),
    ("Yunus", 32, &["yun", "yunus", "jon", "jonah"]),
    ("Mikha", 33, &["mik", "mikha", "mic", "micah"]),
    ("Nahum", 34, &["nah", "nahum"]),
    ("Habakuk", 35, &["hab", "habakuk", "habakkuk"]),
    ("Zefanya", 36, &["zef", "zefanya", "zeph", "zephaniah"]),
    ("Hagai", 37, &["hag", "hagai", "haggai"]),
    ("Zakharia", 38, &["zak", "zakharia", "zech", "zechariah"]),
    ("Maleakhi", 39, &["mal", "maleakhi", "malachi"]),
    ("Matius", 40, &["mat", "matius", "matt", "matthew", "mt"]),
    ("Markus", 41, &["mrk", "markus", "mark", "mk"]),
    ("Lukas", 42, &["luk", "lukas", "luke", "lk"]),
    ("Yohanes", 43, &["yoh", "yohanes", "john", "jn", "joh"]),
    ("Kisah Para Rasul", 44, &["kis", "kisah", "acts", "act"]),
    ("Roma", 45, &["rm", "rom", "roma", "romans"]),
    ("1 Korintus", 46, &["1 kor", "1kor", "1 korintus", "1 cor", "1cor", "1 corinthians"]),
    ("2 Korintus", 47, &["2 kor", "2kor", "2 korintus", "2 cor", "2cor", "2 corinthians"]),
    ("Galatia", 48, &["gal", "galatia", "galatians"]),
    ("Efesus", 49, &["ef", "efesus", "eph", "ephesians"]),
    ("Filipi", 50, &["flp", "fil", "filipi", "phil", "philippians"]),
    ("Kolose", 51, &["kol", "kolose", "col", "colossians"]),
    ("1 Tesalonika", 52, &["1 tes", "1tes", "1 thess", "1thess"]),
    ("2 Tesalonika", 53, &["2 tes", "2tes", "2 thess", "2thess"]),
    ("1 Timotius", 54, &["1 tim", "1tim", "1 timotius", "1 timothy"]),
    ("2 Timotius", 55, &["2 tim", "2tim", "2 timotius", "2 timothy"]),
    ("Titus", 56, &["tit", "titus"]),
    ("Filemon", 57, &["flm", "filemon", "phlm", "philemon"]),
    ("Ibrani", 58, &["ibr", "ibrani", "heb", "hebrews"]),
    ("Yakobus", 59, &["yak", "yakobus", "jas", "james"]),
    ("1 Petrus", 60, &["1 pet", "1pet", "1 petrus", "1 peter"]),
    ("2 Petrus", 61, &["2 pet", "2pet", "2 petrus", "2 peter"]),
    ("1 Yohanes", 62, &["1 yoh", "1yoh", "1 yohanes", "1 jn", "1 john"]),
    ("2 Yohanes", 63, &["2 yoh", "2yoh", "2 yohanes", "2 jn", "2 john"]),
    ("3 Yohanes", 64, &["3 yoh", "3yoh", "3 yohanes", "3 jn", "3 john"]),
    ("Yudas", 65, &["yud", "yudas", "jude"]),
    ("Wahyu", 66, &["why", "wah", "wahyu", "rev", "revelation"]),
];

pub fn normalize_book_name(raw: &str) -> (String, u32) {
    let cleaned = raw.trim().trim_end_matches('.').to_ascii_lowercase();
    for &(canonical, order, aliases) in BOOK_ALIASES {
        if canonical.to_ascii_lowercase() == cleaned || aliases.contains(&cleaned.as_str()) {
            return (canonical.to_string(), order);
        }
    }
    if cleaned.len() >= 3 {
        for &(canonical, order, aliases) in BOOK_ALIASES {
            if canonical.to_ascii_lowercase().starts_with(&cleaned)
                || aliases.iter().any(|a| cleaned.starts_with(a) && a.len() >= 3)
            {
                return (canonical.to_string(), order);
            }
        }
    }
    (raw.trim().to_string(), 99)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefQuery {
    pub book: String,
    pub chapter: u32,
    pub verse_range: Option<(u32, u32)>,
}

fn parse_range_pair(raw: &str) -> Option<(u32, u32)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((a, b)) = trimmed.split_once('-') {
        let start = a.trim().parse::<u32>().ok()?;
        let end = b.trim().parse::<u32>().ok().unwrap_or(start);
        Some((start, end.max(start)))
    } else {
        let v = trimmed.parse::<u32>().ok()?;
        Some((v, v))
    }
}

/// Parses "Yoh 3:16", "Yohanes 3:3-7", "yohan 3 3-7", "Mzm 23", or "1 Kor 13:4".
pub fn parse_reference_query(query: &str) -> Option<RefQuery> {
    let norm = query.replace(" - ", "-").replace(": ", ":");
    let tokens: Vec<&str> = norm.split_whitespace().collect();
    if tokens.len() < 2 {
        return None;
    }

    if tokens.len() >= 3 && tokens[tokens.len() - 2].parse::<u32>().is_ok() {
        if let Some(range) = parse_range_pair(tokens[tokens.len() - 1]) {
            let chapter = tokens[tokens.len() - 2].parse::<u32>().ok()?;
            let book_raw = tokens[..tokens.len() - 2].join(" ");
            let (book, order) = normalize_book_name(&book_raw);
            if order != 99 || book.len() >= 2 {
                return Some(RefQuery { book, chapter, verse_range: Some(range) });
            }
        }
    }

    let last = tokens[tokens.len() - 1];
    let book_raw = tokens[..tokens.len() - 1].join(" ");
    let (book, order) = normalize_book_name(&book_raw);
    if order == 99 && book.len() < 2 {
        return None;
    }

    if let Some((ch_str, vs_str)) = last.split_once(':') {
        let chapter = ch_str.parse::<u32>().ok()?;
        let verse_range = parse_range_pair(vs_str);
        Some(RefQuery { book, chapter, verse_range })
    } else if let Ok(chapter) = last.parse::<u32>() {
        Some(RefQuery { book, chapter, verse_range: None })
    } else {
        None
    }
}
