pub mod bits;
pub mod decode;

pub use bits::{parse_fields, Field, FieldError};
pub use decode::{decode, parse_value, render, DecodedField};
