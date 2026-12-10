use datapier_core::model::Value;
use datapier_core::value::{
    ValueBuffer, ValueKind, format_json, from_bytes, image_mime, parse_hex, to_bytes, validate_json,
};

#[test]
fn bytes_and_null_remain_distinct() {
    let raw = [0, 255, 10, 13];
    let value = from_bytes(ValueKind::Bytes, Some(&raw)).unwrap();
    assert_eq!(to_bytes(&value).unwrap().1.unwrap(), raw);
    assert_eq!(
        from_bytes(ValueKind::Bytes, Some(&[])).unwrap(),
        Value::Bytes(String::new())
    );
    assert_eq!(from_bytes(ValueKind::Null, None).unwrap(), Value::Null);
    assert!(from_bytes(ValueKind::Null, Some(&[])).is_err());
    assert!(from_bytes(ValueKind::Bytes, None).is_err());
}

#[test]
fn mysql_time_preserves_negative_and_long_durations() {
    let raw = b"-838:59:59.123456";
    assert_eq!(
        from_bytes(ValueKind::Time, Some(raw)).unwrap(),
        Value::Time("-838:59:59.123456".into())
    );
    assert!(from_bytes(ValueKind::Time, Some(b"839:00:00")).is_err());
    assert!(from_bytes(ValueKind::Time, Some(b"12:60:00")).is_err());
}
#[test]
fn patch_is_atomic_and_checks_revision_and_utf8_boundaries() {
    let mut buffer = ValueBuffer::new(&Value::Text("a中文😀".into()), 20).unwrap();
    assert!(buffer.patch(0, 2..3, b"x", true).is_err());
    assert_eq!(buffer.revision(), 0);
    assert_eq!(buffer.patch(0, 1..4, "好".as_bytes(), true).unwrap(), 1);
    assert!(buffer.patch(0, 0..1, b"z", true).is_err());
    assert!(buffer.patch(1, 0..1, &[0; 20], false).is_err());
    assert_eq!(buffer.value().unwrap(), Value::Text("a好文😀".into()));
    assert_eq!(buffer.read(1, 3).unwrap(), "好".as_bytes());
}

#[test]
fn hex_requires_complete_pairs() {
    assert_eq!(parse_hex("00 ff\n12", 3).unwrap(), [0, 255, 18]);
    assert!(parse_hex("0 f", 3).is_err());
    assert!(parse_hex("00 zz", 3).is_err());
    assert!(parse_hex("001", 3).is_err());
    assert!(parse_hex("0000", 1).is_err());
}

#[test]
fn json_precision_order_and_duplicate_keys() {
    let input = r#"{"z":123456789012345678901234567890,"a":0.1234567890123456789012345}"#;
    let formatted = format_json(input, 1024).unwrap();
    assert!(formatted.contains("123456789012345678901234567890"));
    assert!(formatted.contains("0.1234567890123456789012345"));
    assert!(formatted.find("\"z\"").unwrap() < formatted.find("\"a\"").unwrap());
    let repeated = r#"{"x":1,"x":2}"#;
    assert!(validate_json(repeated).is_ok());
    assert!(format_json(repeated, 1024).is_err());
    assert!(from_bytes(ValueKind::Json, Some(repeated.as_bytes())).is_err());
}

#[test]
fn image_formats_are_identified_without_decoding() {
    for (bytes, mime) in [
        (&b"\x89PNG\r\n\x1a\noriginal"[..], "image/png"),
        (&b"\xff\xd8\xfforiginal"[..], "image/jpeg"),
        (&b"GIF89aoriginal"[..], "image/gif"),
        (&b"GIF87aoriginal"[..], "image/gif"),
        (&b"RIFF\x00\x00\x00\x00WEBPoriginal"[..], "image/webp"),
        (
            &b"<?xml version='1.0'?><!-- comment --><svg/>"[..],
            "image/svg+xml",
        ),
        (
            &b"<!DOCTYPE svg [<!ENTITY name 'x'>]><svg/>"[..],
            "image/svg+xml",
        ),
    ] {
        assert_eq!(image_mime(bytes).unwrap(), mime);
    }
    assert!(image_mime(b"not an image").is_err());
    assert!(image_mime(b"<svg").is_err());
    assert!(image_mime(b"<svg>\xff</svg>").is_err());
    let mut svg = b"<svg>".to_vec();
    svg.resize(256 * 1024, b' ');
    assert_eq!(image_mime(&svg).unwrap(), "image/svg+xml");
    svg.push(b' ');
    assert_eq!(image_mime(&svg).unwrap_err().code, "resource_limit");
}
