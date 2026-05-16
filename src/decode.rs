use crate::bits::Field;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedField {
    pub name: String,
    pub bit: u8,
    pub set: bool,
}

pub fn decode(value: u64, fields: &[Field]) -> Vec<DecodedField> {
    fields
        .iter()
        .map(|field| DecodedField {
            name: field.name.clone(),
            bit: field.bit,
            set: value & (1u64 << (field.bit as u32)) != 0,
        })
        .collect()
}

pub fn render(value: u64, decoded: &[DecodedField]) -> String {
    let mut out = format!("{value}:");
    for field in decoded {
        out.push(' ');
        out.push_str(&field.name);
        out.push('=');
        out.push_str(if field.set { "true" } else { "false" });
    }
    out
}

pub fn parse_value(raw: &str) -> Result<u64, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("empty value".to_string());
    }

    let (digits, radix) = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => (hex, 16),
        None => (text, 10),
    };

    u64::from_str_radix(digits, radix).map_err(|_| format!("invalid value: {raw}"))
}
