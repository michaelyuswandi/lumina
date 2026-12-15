use rusqlite::params;

use crate::bible::books::{parse_reference_query, BibleBookInfo, BibleStatus, BibleVerse};
use crate::bible::parser::starter_verses;

use super::Database;

impl Database {
    pub fn migrate_bible(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS bible_verses (
                version TEXT NOT NULL,
                book TEXT NOT NULL,
                book_order INTEGER NOT NULL,
                chapter INTEGER NOT NULL,
                verse INTEGER NOT NULL,
                text TEXT NOT NULL,
                PRIMARY KEY (version, book, chapter, verse)
            );
            CREATE INDEX IF NOT EXISTS idx_bible_ref
                ON bible_verses(version, book_order, chapter, verse);
            CREATE VIRTUAL TABLE IF NOT EXISTS bible_fts USING fts5(
                version UNINDEXED,
                book,
                chapter UNINDEXED,
                verse UNINDEXED,
                text
            );
            ",
        )
        .map_err(|e| e.to_string())?;

        let tb_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM bible_verses WHERE version = 'TB'", [], |r| r.get(0))
            .unwrap_or(0);
        drop(conn);
        if tb_count < 1000 {
            let _ = self.insert_bible_verses(&starter_verses());
        }
        Ok(())
    }

    pub fn bible_status(&self) -> Result<BibleStatus, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM bible_verses", [], |r| r.get(0))
            .unwrap_or(0);
        let mut stmt = conn
            .prepare("SELECT DISTINCT version FROM bible_verses ORDER BY version ASC")
            .map_err(|e| e.to_string())?;
        let versions = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        Ok(BibleStatus {
            total_verses: total as usize,
            versions,
        })
    }

    pub fn insert_bible_verses(&self, verses: &[BibleVerse]) -> Result<usize, String> {
        let mut conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let versions: std::collections::HashSet<&str> =
            verses.iter().map(|v| v.version.as_str()).collect();
        {
            for ver in versions {
                tx.execute("DELETE FROM bible_verses WHERE version = ?1", params![ver])
                    .map_err(|e| e.to_string())?;
                tx.execute("DELETE FROM bible_fts WHERE version = ?1", params![ver])
                    .map_err(|e| e.to_string())?;
            }
            let mut ins = tx
                .prepare(
                    "INSERT INTO bible_verses (version, book, book_order, chapter, verse, text)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                )
                .map_err(|e| e.to_string())?;
            let mut ins_fts = tx
                .prepare("INSERT INTO bible_fts (version, book, chapter, verse, text) VALUES (?1, ?2, ?3, ?4, ?5)")
                .map_err(|e| e.to_string())?;

            for v in verses {
                ins.execute(params![v.version, v.book, v.book_order, v.chapter, v.verse, v.text])
                    .map_err(|e| e.to_string())?;
                ins_fts
                    .execute(params![v.version, v.book, v.chapter, v.verse, v.text])
                    .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(verses.len())
    }

    pub fn list_bible_books(&self, version: Option<&str>) -> Result<Vec<BibleBookInfo>, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let ver_filter = version.map(str::trim).filter(|s| !s.is_empty() && *s != "ALL");
        let mut stmt = conn
            .prepare(
                "SELECT book, MIN(book_order) AS ord, MAX(chapter) AS ch
                 FROM bible_verses
                 WHERE (?1 IS NULL OR version = ?1)
                 GROUP BY book
                 ORDER BY ord ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![ver_filter], |r| {
                Ok(BibleBookInfo {
                    book: r.get(0)?,
                    book_order: r.get(1)?,
                    chapters: r.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn search_bible(
        &self,
        query: &str,
        version: Option<&str>,
        book: Option<&str>,
        chapter: Option<u32>,
        verse_start: Option<u32>,
        verse_end: Option<u32>,
    ) -> Result<Vec<BibleVerse>, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let q = query.trim();
        let ver_filter = version.map(str::trim).filter(|s| !s.is_empty() && *s != "ALL");
        let book_filter = book.map(str::trim).filter(|s| !s.is_empty());

        if let (true, Some(bk)) = (q.is_empty(), book_filter) {
            let ch = chapter.unwrap_or(1);
            let vs = verse_start.unwrap_or(1);
            let ve = verse_end.unwrap_or(999).max(vs);
            let mut stmt = conn
                .prepare(
                    "SELECT version, book, book_order, chapter, verse, text FROM bible_verses
                     WHERE LOWER(book) = LOWER(?1) AND chapter = ?2 AND verse BETWEEN ?3 AND ?4
                       AND (?5 IS NULL OR version = ?5)
                     ORDER BY version ASC, verse ASC LIMIT 200",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![bk, ch, vs, ve, ver_filter], map_verse)
                .map_err(|e| e.to_string())?;
            return rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string());
        }

        if q.is_empty() {
            let mut stmt = conn
                .prepare(
                    "SELECT version, book, book_order, chapter, verse, text FROM bible_verses
                     WHERE (?1 IS NULL OR version = ?1)
                     ORDER BY book_order ASC, chapter ASC, verse ASC LIMIT 50",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![ver_filter], map_verse)
                .map_err(|e| e.to_string())?;
            return rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string());
        }

        if let Some(rq) = parse_reference_query(q) {
            let (v_start, v_end) = rq.verse_range.unwrap_or((1, 999));
            let mut stmt = conn
                .prepare(
                    "SELECT version, book, book_order, chapter, verse, text FROM bible_verses
                     WHERE LOWER(book) = LOWER(?1) AND chapter = ?2 AND verse BETWEEN ?3 AND ?4
                       AND (?5 IS NULL OR version = ?5)
                     ORDER BY version ASC, verse ASC LIMIT 200",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![rq.book, rq.chapter, v_start, v_end, ver_filter], map_verse)
                .map_err(|e| e.to_string())?;
            let list: Vec<_> = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
            if !list.is_empty() {
                return Ok(list);
            }
        }

        let match_expr = q
            .split_whitespace()
            .map(|t| format!("\"{}\"*", t.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" AND ");
        if match_expr.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = conn
            .prepare(
                "SELECT bv.version, bv.book, bv.book_order, bv.chapter, bv.verse, bv.text
                 FROM bible_fts f
                 JOIN bible_verses bv ON bv.version = f.version AND bv.book = f.book AND bv.chapter = f.chapter AND bv.verse = f.verse
                 WHERE bible_fts MATCH ?1 AND (?2 IS NULL OR bv.version = ?2)
                   AND (?3 IS NULL OR LOWER(bv.book) = LOWER(?3))
                 ORDER BY bv.book_order ASC, bv.chapter ASC, bv.verse ASC LIMIT 80",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![match_expr, ver_filter, book_filter], map_verse)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }
}

fn map_verse(row: &rusqlite::Row) -> rusqlite::Result<BibleVerse> {
    Ok(BibleVerse {
        version: row.get(0)?,
        book: row.get(1)?,
        book_order: row.get(2)?,
        chapter: row.get(3)?,
        verse: row.get(4)?,
        text: row.get(5)?,
    })
}
