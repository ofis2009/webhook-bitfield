use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub bit: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldError {
    Empty,
    EmptyName,
    BadName(String),
    BadBit(String),
    BitOutOfRange(u16),
    DuplicateName(String),
    DuplicateBit(u8),
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FieldError::Empty => write!(f, "field list is empty"),
            FieldError::EmptyName => write!(f, "field name is empty"),
            FieldError::BadName(name) => write!(f, "invalid field name: {name}"),
            FieldError::BadBit(bit) => write!(f, "invalid bit index: {bit}"),
            FieldError::BitOutOfRange(bit) => write!(f, "bit index out of range: {bit}"),
            FieldError::DuplicateName(name) => write!(f, "duplicate field name: {name}"),
            FieldError::DuplicateBit(bit) => write!(f, "duplicate bit index: {bit}"),
        }
    }
}

impl std::error::Error for FieldError {}

pub fn parse_fields(input: &str) -> Result<Vec<Field>, FieldError> {
    if input.trim().is_empty() {
        return Err(FieldError::Empty);
    }

    let mut fields = Vec::new();
    let mut next_bit: u16 = 0;

    for raw in input.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            return Err(FieldError::EmptyName);
        }

        let (name, explicit) = match token.split_once('@') {
            Some((name, bit)) => (name.trim(), Some(bit.trim())),
            None => (token, None),
        };

        if name.is_empty() {
            return Err(FieldError::EmptyName);
        }
        if !valid_name(name) {
            return Err(FieldError::BadName(name.to_string()));
        }

        let bit = match explicit {
            Some(text) => text
                .parse::<u16>()
                .map_err(|_| FieldError::BadBit(text.to_string()))?,
            None => next_bit,
        };

        if bit > 63 {
            return Err(FieldError::BitOutOfRange(bit));
        }
        let bit = bit as u8;

        if fields.iter().any(|field: &Field| field.name.as_str() == name) {
            return Err(FieldError::DuplicateName(name.to_string()));
        }
        if fields.iter().any(|field| field.bit == bit) {
            return Err(FieldError::DuplicateBit(bit));
        }

        fields.push(Field {
            name: name.to_string(),
            bit,
        });
        next_bit = bit as u16 + 1;
    }

    Ok(fields)
}

fn valid_name(name: &str) -> bool {
    name.len() <= 48
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
