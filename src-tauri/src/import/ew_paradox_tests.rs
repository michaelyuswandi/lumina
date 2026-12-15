use super::ew_paradox::parse_paradox_bytes;

#[test]
fn parses_synthetic_paradox_db_and_mb_type2_and_type3() {
    let header_size = 0x800usize;
    let block_size = 2048usize;
    let record_size = 30 + 20 + 20; // Title(30), Author(20), Words(10 leader + 10 blob desc)
    let mut db = vec![0u8; header_size + block_size];

    db[0x00..0x02].copy_from_slice(&(record_size as u16).to_le_bytes());
    db[0x02..0x04].copy_from_slice(&(header_size as u16).to_le_bytes());
    db[0x05] = 2;
    db[0x0E..0x10].copy_from_slice(&1u16.to_le_bytes());
    db[0x21..0x23].copy_from_slice(&3u16.to_le_bytes());
    db[0x39] = 0x05;

    db[0x78] = 0x01; db[0x79] = 30;
    db[0x7A] = 0x01; db[0x7B] = 20;
    db[0x7C] = 0x0E; db[0x7D] = 20;

    let names_off = 0x78 + 6 + 4 + 12 + 79;
    let names = b"Title\0Author\0Words\0";
    db[names_off..names_off + names.len()].copy_from_slice(names);

    let mut mb = vec![0u8; 0x3000];
    let rtf1 = br#"{\rtf1\ansi Kasih setia-Mu\par Kekal selamanya}"#;
    mb[0x1000] = 2;
    mb[0x1009..0x1009 + rtf1.len()].copy_from_slice(rtf1);

    let rtf2 = br#"{\rtf1\ansi Hanya dekat Allahku}"#;
    mb[0x2000] = 3;
    mb[0x200C] = 32;
    mb[0x2000 + 32 * 16..0x2000 + 32 * 16 + rtf2.len()].copy_from_slice(rtf2);

    db[header_size + 4..header_size + 6].copy_from_slice(&(record_size as i16).to_le_bytes());

    let r0 = header_size + 6;
    db[r0..r0 + 11].copy_from_slice(b"Kasih Setia");
    db[r0 + 30..r0 + 36].copy_from_slice(b"Jemaat");
    let desc0 = r0 + 50 + 10;
    db[desc0..desc0 + 4].copy_from_slice(&(0x1000u32 | 0xFF).to_le_bytes());
    db[desc0 + 4..desc0 + 8].copy_from_slice(&(rtf1.len() as u32).to_le_bytes());

    let r1 = r0 + record_size;
    db[r1..r1 + 11].copy_from_slice(b"Hanya Dekat");
    db[r1 + 30..r1 + 36].copy_from_slice(b"Pemazm");
    let desc1 = r1 + 50 + 10;
    db[desc1..desc1 + 4].copy_from_slice(&(0x2000u32).to_le_bytes());
    db[desc1 + 4..desc1 + 8].copy_from_slice(&(rtf2.len() as u32).to_le_bytes());

    let items = parse_paradox_bytes(&db, &mb).unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].title, "Kasih Setia");
    assert!(items[0].slides[0].lines.contains("Kasih setia-Mu"));
    assert_eq!(items[1].title, "Hanya Dekat");
    assert!(items[1].slides[0].lines.contains("Hanya dekat Allahku"));
}
