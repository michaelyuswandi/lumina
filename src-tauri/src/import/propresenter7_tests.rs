use super::propresenter7::parse_propresenter7_bytes;
use super::proto_wire::{encode_bytes_field, encode_varint_field};

fn make_uuid(s: &str) -> Vec<u8> {
    let mut b = Vec::new();
    encode_bytes_field(1, s.as_bytes(), &mut b);
    b
}

fn make_cue(uuid: &str, label: &str, rtf: &str) -> Vec<u8> {
    let mut text = Vec::new();
    encode_bytes_field(3, rtf.as_bytes(), &mut text);
    let mut gfx = Vec::new();
    encode_bytes_field(12, &text, &mut gfx);
    let mut elem_wrap = Vec::new();
    encode_bytes_field(1, &gfx, &mut elem_wrap);
    let mut base_slide = Vec::new();
    encode_bytes_field(1, &elem_wrap, &mut base_slide);
    let mut pres_slide = Vec::new();
    encode_bytes_field(1, &base_slide, &mut pres_slide);
    let mut slide_type = Vec::new();
    encode_bytes_field(2, &pres_slide, &mut slide_type);

    let mut lbl = Vec::new();
    encode_bytes_field(1, label.as_bytes(), &mut lbl);
    let mut action = Vec::new();
    encode_bytes_field(3, &lbl, &mut action);
    encode_varint_field(4, 1, &mut action);
    encode_bytes_field(14, &slide_type, &mut action);

    let mut cue = Vec::new();
    encode_bytes_field(1, &make_uuid(uuid), &mut cue);
    encode_varint_field(4, 1, &mut cue);
    encode_bytes_field(10, &action, &mut cue);
    cue
}

#[test]
fn decodes_propresenter7_binary_presentation_with_arrangement() {
    let mut ccli = Vec::new();
    encode_bytes_field(1, b"Matt Redman", &mut ccli);
    encode_bytes_field(4, b"6016351", &mut ccli);
    encode_bytes_field(5, b"10,000 Reasons", &mut ccli);

    let mut g1_meta = Vec::new();
    encode_bytes_field(1, &make_uuid("g1"), &mut g1_meta);
    encode_bytes_field(2, b"Verse 1", &mut g1_meta);
    let mut cg1 = Vec::new();
    encode_bytes_field(1, &g1_meta, &mut cg1);
    encode_bytes_field(2, &make_uuid("c1"), &mut cg1);

    let mut g2_meta = Vec::new();
    encode_bytes_field(1, &make_uuid("g2"), &mut g2_meta);
    encode_bytes_field(2, b"Chorus", &mut g2_meta);
    let mut cg2 = Vec::new();
    encode_bytes_field(1, &g2_meta, &mut cg2);
    encode_bytes_field(2, &make_uuid("c2"), &mut cg2);

    let mut arr = Vec::new();
    encode_bytes_field(1, &make_uuid("arr1"), &mut arr);
    encode_bytes_field(2, b"Sunday", &mut arr);
    encode_bytes_field(3, &make_uuid("g2"), &mut arr);
    encode_bytes_field(3, &make_uuid("g1"), &mut arr);
    encode_bytes_field(3, &make_uuid("g2"), &mut arr);

    let mut pres = Vec::new();
    encode_bytes_field(2, &make_uuid("pres-uuid-1"), &mut pres);
    encode_bytes_field(3, b"10,000 Reasons", &mut pres);
    encode_bytes_field(9, &make_uuid("arr1"), &mut pres);
    encode_bytes_field(10, &ccli, &mut pres);
    encode_bytes_field(11, &arr, &mut pres);
    encode_bytes_field(12, &cg1, &mut pres);
    encode_bytes_field(12, &cg2, &mut pres);
    encode_bytes_field(13, &make_cue("c1", "", r#"{\rtf1\ansi The sun comes up\par It's a new day}"#), &mut pres);
    encode_bytes_field(13, &make_cue("c2", "", r#"{\rtf1\ansi Bless the Lord O my soul}"#), &mut pres);

    let item = parse_propresenter7_bytes(&pres, "fallback", 1).unwrap();
    assert_eq!(item.title, "10,000 Reasons");
    assert_eq!(item.author, "Matt Redman");
    assert_eq!(item.slides.len(), 3);
    assert_eq!(item.slides[0].label, "C");
    assert_eq!(item.slides[0].lines, "Bless the Lord O my soul");
    assert_eq!(item.slides[1].label, "V1");
    assert_eq!(item.slides[1].lines, "The sun comes up\nIt's a new day");
    assert_eq!(item.slides[2].label, "C");
    assert!(item.slides[0].notes.contains("6016351"));
}
