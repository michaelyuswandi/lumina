use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;

const SIG_LOCAL: u32 = 0x0403_4b50;
const SIG_CENTRAL: u32 = 0x0201_4b50;
const SIG_EOCD: u32 = 0x0605_4b50;
const METHOD_STORE: u16 = 0;
const METHOD_DEFLATE: u16 = 8;

struct CentralEntry { name: String, method: u16, crc32: u32, comp_size: u32, uncomp_size: u32, local_offset: u32 }

#[derive(Debug, Clone)]
pub struct ZipEntryInfo {
    pub name: String,
    pub method: u16,
    pub crc32: u32,
    pub comp_size: u32,
    pub uncomp_size: u32,
    pub local_offset: u64,
}

#[inline] fn pu16(v: &mut Vec<u8>, x: u16) { v.extend_from_slice(&x.to_le_bytes()); }
#[inline] fn pu32(v: &mut Vec<u8>, x: u32) { v.extend_from_slice(&x.to_le_bytes()); }
#[inline] fn ru16(b: &[u8], i: usize) -> u16 { u16::from_le_bytes([b[i], b[i + 1]]) }
#[inline] fn ru32(b: &[u8], i: usize) -> u32 { u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) }

pub fn crc32_update(mut crc: u32, data: &[u8]) -> u32 {
    crc = !crc;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

pub fn is_zip_file(path: &Path) -> bool {
    let Ok(mut f) = File::open(path) else { return false };
    let mut magic = [0u8; 4];
    f.read_exact(&mut magic).is_ok() && magic == [0x50, 0x4b, 0x03, 0x04]
}

pub struct ZipWriter {
    out: BufWriter<File>,
    offset: u64,
    entries: Vec<CentralEntry>,
}

impl ZipWriter {
    pub fn create(path: &Path) -> Result<Self, String> {
        let file = File::create(path).map_err(|e| format!("Failed creating bundle: {e}"))?;
        Ok(Self { out: BufWriter::with_capacity(64 * 1024, file), offset: 0, entries: Vec::new() })
    }

    pub fn add_deflated_bytes(&mut self, name: &str, raw: &[u8]) -> Result<(), String> {
        let crc = crc32_update(0, raw);
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(raw).map_err(|e| e.to_string())?;
        let comp = enc.finish().map_err(|e| e.to_string())?;
        self.write_local_and_record(name, METHOD_DEFLATE, crc, comp.len() as u64, raw.len() as u64)?;
        self.write_bytes(&comp)
    }

    pub fn add_stored_file(&mut self, name: &str, src: &Path) -> Result<u64, String> {
        let mut f = File::open(src).map_err(|e| format!("Cannot read {}: {e}", src.display()))?;
        let mut buf = [0u8; 64 * 1024];
        let (mut crc, mut total) = (0u32, 0u64);
        loop {
            let n = f.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 { break; }
            crc = crc32_update(crc, &buf[..n]);
            total += n as u64;
        }
        if total > u32::MAX as u64 { return Err(format!("File exceeds 4 GB ZIP limit: {}", src.display())); }
        f.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        self.write_local_and_record(name, METHOD_STORE, crc, total, total)?;
        loop {
            let n = f.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 { break; }
            self.write_bytes(&buf[..n])?;
        }
        Ok(total)
    }

    fn write_local_and_record(&mut self, name: &str, method: u16, crc32: u32, comp: u64, uncomp: u64) -> Result<(), String> {
        if self.offset > u32::MAX as u64 || comp > u32::MAX as u64 || uncomp > u32::MAX as u64 {
            return Err("Bundle exceeds 4 GB standard ZIP limit".into());
        }
        let local_offset = self.offset as u32;
        let nb = name.as_bytes();
        let mut hdr = Vec::with_capacity(30 + nb.len());
        pu32(&mut hdr, SIG_LOCAL); pu16(&mut hdr, 20); pu16(&mut hdr, 0x0800); pu16(&mut hdr, method);
        pu32(&mut hdr, 0); pu32(&mut hdr, crc32); pu32(&mut hdr, comp as u32); pu32(&mut hdr, uncomp as u32);
        pu16(&mut hdr, nb.len() as u16); pu16(&mut hdr, 0);
        hdr.extend_from_slice(nb);
        self.write_bytes(&hdr)?;
        self.entries.push(CentralEntry {
            name: name.to_string(), method, crc32, comp_size: comp as u32, uncomp_size: uncomp as u32, local_offset,
        });
        Ok(())
    }

    fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.out.write_all(bytes).map_err(|e| format!("Bundle write failed: {e}"))?;
        self.offset += bytes.len() as u64;
        Ok(())
    }

    pub fn finish(mut self) -> Result<u64, String> {
        let cd_offset = self.offset;
        let entries = std::mem::take(&mut self.entries);
        for e in &entries {
            let nb = e.name.as_bytes();
            let mut cd = Vec::with_capacity(46 + nb.len());
            pu32(&mut cd, SIG_CENTRAL); pu16(&mut cd, 20); pu16(&mut cd, 20); pu16(&mut cd, 0x0800);
            pu16(&mut cd, e.method); pu32(&mut cd, 0); pu32(&mut cd, e.crc32);
            pu32(&mut cd, e.comp_size); pu32(&mut cd, e.uncomp_size);
            pu16(&mut cd, nb.len() as u16); pu16(&mut cd, 0); pu16(&mut cd, 0);
            pu16(&mut cd, 0); pu16(&mut cd, 0); pu32(&mut cd, 0); pu32(&mut cd, e.local_offset);
            cd.extend_from_slice(nb);
            self.write_bytes(&cd)?;
        }
        let cd_size = self.offset - cd_offset;
        let count = entries.len() as u16;
        let mut eocd = Vec::with_capacity(22);
        pu32(&mut eocd, SIG_EOCD); pu16(&mut eocd, 0); pu16(&mut eocd, 0);
        pu16(&mut eocd, count); pu16(&mut eocd, count);
        pu32(&mut eocd, cd_size as u32); pu32(&mut eocd, cd_offset as u32); pu16(&mut eocd, 0);
        self.write_bytes(&eocd)?;
        self.out.flush().map_err(|e| e.to_string())?;
        Ok(self.offset)
    }
}

pub struct ZipReader {
    file: File,
    entries: Vec<ZipEntryInfo>,
}

impl ZipReader {
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| format!("Cannot open bundle: {e}"))?;
        let file_len = file.metadata().map_err(|e| e.to_string())?.len();
        if file_len < 22 { return Err("Invalid bundle file (too small)".into()); }
        let scan_len = file_len.min(65_557) as usize;
        file.seek(SeekFrom::End(-(scan_len as i64))).map_err(|e| e.to_string())?;
        let mut tail = vec![0u8; scan_len];
        file.read_exact(&mut tail).map_err(|e| e.to_string())?;
        let eocd_pos = (0..=scan_len - 22).rev().find(|&i| ru32(&tail, i) == SIG_EOCD)
            .ok_or_else(|| "Invalid Lumina bundle (missing ZIP directory)".to_string())?;
        let count = ru16(&tail, eocd_pos + 10) as usize;
        let cd_size = ru32(&tail, eocd_pos + 12) as usize;
        let cd_offset = ru32(&tail, eocd_pos + 16) as u64;
        file.seek(SeekFrom::Start(cd_offset)).map_err(|e| e.to_string())?;
        let mut cd = vec![0u8; cd_size];
        file.read_exact(&mut cd).map_err(|e| e.to_string())?;
        let mut entries = Vec::with_capacity(count);
        let mut pos = 0usize;
        for _ in 0..count {
            if pos + 46 > cd.len() { break; }
            if ru32(&cd, pos) != SIG_CENTRAL { return Err("Corrupt ZIP central directory".into()); }
            let (nlen, elen, clen) = (ru16(&cd, pos + 28) as usize, ru16(&cd, pos + 30) as usize, ru16(&cd, pos + 32) as usize);
            entries.push(ZipEntryInfo {
                name: String::from_utf8_lossy(&cd[pos + 46..pos + 46 + nlen]).to_string(),
                method: ru16(&cd, pos + 10),
                crc32: ru32(&cd, pos + 16),
                comp_size: ru32(&cd, pos + 20),
                uncomp_size: ru32(&cd, pos + 24),
                local_offset: ru32(&cd, pos + 42) as u64,
            });
            pos += 46 + nlen + elen + clen;
        }
        Ok(Self { file, entries })
    }

    pub fn entry_names(&self) -> Vec<String> {
        self.entries.iter().map(|e| e.name.clone()).collect()
    }

    fn seek_data(&mut self, entry: &ZipEntryInfo) -> Result<(), String> {
        self.file.seek(SeekFrom::Start(entry.local_offset)).map_err(|e| e.to_string())?;
        let mut lh = [0u8; 30];
        self.file.read_exact(&mut lh).map_err(|e| e.to_string())?;
        if ru32(&lh, 0) != SIG_LOCAL { return Err("Corrupt ZIP local header".into()); }
        let skip = 30 + ru16(&lh, 26) as u64 + ru16(&lh, 28) as u64;
        self.file.seek(SeekFrom::Start(entry.local_offset + skip)).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn read_entry_bytes(&mut self, name: &str) -> Result<Vec<u8>, String> {
        let entry = self.entries.iter().find(|e| e.name == name).cloned()
            .ok_or_else(|| format!("Missing bundle entry: {name}"))?;
        self.seek_data(&entry)?;
        let mut comp = vec![0u8; entry.comp_size as usize];
        self.file.read_exact(&mut comp).map_err(|e| e.to_string())?;
        let raw = match entry.method {
            METHOD_STORE => comp,
            METHOD_DEFLATE => {
                let mut out = Vec::with_capacity(entry.uncomp_size as usize);
                DeflateDecoder::new(&comp[..]).read_to_end(&mut out).map_err(|e| format!("Deflate error: {e}"))?;
                out
            }
            m => return Err(format!("Unsupported ZIP compression method: {m}")),
        };
        if crc32_update(0, &raw) != entry.crc32 { return Err(format!("CRC mismatch for {name}")); }
        Ok(raw)
    }

    pub fn extract_entry_to_file(&mut self, name: &str, dest: &Path) -> Result<u64, String> {
        let entry = self.entries.iter().find(|e| e.name == name).cloned()
            .ok_or_else(|| format!("Missing bundle entry: {name}"))?;
        if let Some(parent) = dest.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        self.seek_data(&entry)?;
        let mut out = BufWriter::with_capacity(64 * 1024, File::create(dest).map_err(|e| e.to_string())?);
        let limited = (&mut self.file).take(entry.comp_size as u64);
        let (mut buf, mut crc, mut written) = ([0u8; 64 * 1024], 0u32, 0u64);
        let mut copy_loop = |r: &mut dyn Read| -> Result<(), String> {
            loop {
                let n = r.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 { break; }
                crc = crc32_update(crc, &buf[..n]);
                out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                written += n as u64;
            }
            Ok(())
        };
        match entry.method {
            METHOD_STORE => { let mut lr = limited; copy_loop(&mut lr)?; }
            METHOD_DEFLATE => { let mut dec = DeflateDecoder::new(limited); copy_loop(&mut dec)?; }
            m => return Err(format!("Unsupported ZIP compression method: {m}")),
        }
        out.flush().map_err(|e| e.to_string())?;
        if crc != entry.crc32 { let _ = fs::remove_file(dest); return Err(format!("CRC mismatch for {name}")); }
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_roundtrip_deflate_and_stored_file() {
        let dir = std::env::temp_dir().join(format!("lumina-zip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let src_bin = dir.join("sample.bin");
        let payload: Vec<u8> = (0..5000).map(|i| (i % 251) as u8).collect();
        fs::write(&src_bin, &payload).unwrap();
        let archive = dir.join("test.lumina");
        let mut w = ZipWriter::create(&archive).unwrap();
        w.add_deflated_bytes("manifest.json", br#"{"version":1,"ok":true}"#).unwrap();
        w.add_stored_file("media/sample.bin", &src_bin).unwrap();
        w.finish().unwrap();
        assert!(is_zip_file(&archive));
        let mut r = ZipReader::open(&archive).unwrap();
        assert_eq!(r.read_entry_bytes("manifest.json").unwrap(), br#"{"version":1,"ok":true}"#);
        let out_bin = dir.join("extracted.bin");
        assert_eq!(r.extract_entry_to_file("media/sample.bin", &out_bin).unwrap(), payload.len() as u64);
        assert_eq!(fs::read(&out_bin).unwrap(), payload);
        let _ = fs::remove_dir_all(&dir);
    }
}
