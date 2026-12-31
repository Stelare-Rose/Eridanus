pub mod parse_value;
pub mod lines;
pub mod file;
pub mod types;
pub mod serialize_value;

pub use eri_derive::{Eri, AsValue};
pub use anyhow;

pub use parse_value::{parse_val};
pub use serialize_value::{serialize_val};
pub use lines::{parse_line, serialize_line};
pub use file::{parse, serialize};
pub use types::{Value, Eri, value_impls::{get, put, AsValue}};
