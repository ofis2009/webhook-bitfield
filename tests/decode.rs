use bitfield_core::bits::{parse_fields, FieldError};
use bitfield_core::decode::{decode, parse_value, render};

#[test]
fn assigns_fields_from_lsb() {
    let fields = parse_fields("a,b,c,d").unwrap();
    assert_eq!(fields[0].bit, 0);
    assert_eq!(fields[1].bit, 1);
    assert_eq!(fields[2].bit, 2);
    assert_eq!(fields[3].bit, 3);
}

#[test]
fn decodes_webhook_flags() {
    let fields = parse_fields("signature_valid,retry,replay,compressed").unwrap();
    let decoded = decode(11, &fields);
    let flags: Vec<(&str, bool)> = decoded
        .iter()
        .map(|field| (field.name.as_str(), field.set))
        .collect();
    assert_eq!(
        flags,
        vec![
            ("signature_valid", true),
            ("retry", true),
            ("replay", false),
            ("compressed", true),
        ]
    );
}

#[test]
fn renders_stable_line() {
    let fields = parse_fields("a,b,c,d").unwrap();
    let line = render(11, &decode(11, &fields));
    assert_eq!(line, "11: a=true b=true c=false d=true");
}

#[test]
fn accepts_explicit_bit_positions() {
    let fields = parse_fields("a@2,b,c").unwrap();
    assert_eq!(
        fields[0],
        bitfield_core::Field {
            name: "a".to_string(),
            bit: 2
        }
    );
    assert_eq!(fields[1].bit, 3);
    assert_eq!(fields[2].bit, 4);
}

#[test]
fn rejects_duplicate_bits() {
    let err = parse_fields("a@1,b@1").unwrap_err();
    assert_eq!(err, FieldError::DuplicateBit(1));
}

#[test]
fn rejects_duplicate_names() {
    let err = parse_fields("a,a").unwrap_err();
    assert_eq!(err, FieldError::DuplicateName("a".to_string()));
}

#[test]
fn rejects_out_of_range_bits() {
    let err = parse_fields("a@64").unwrap_err();
    assert_eq!(err, FieldError::BitOutOfRange(64));
}

#[test]
fn parses_decimal_and_hex_values() {
    assert_eq!(parse_value("11").unwrap(), 11);
    assert_eq!(parse_value("0x0b").unwrap(), 11);
    assert_eq!(parse_value(" 0X0B ").unwrap(), 11);
}

#[test]
fn rejects_bad_values() {
    assert!(parse_value("nope").is_err());
    assert!(parse_value("0x").is_err());
    assert!(parse_value(" ").is_err());
}
