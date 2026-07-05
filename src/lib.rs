pub mod parse_value;
pub mod lines;
pub mod file;
pub mod types;

pub use parse_value::{parse_val};
pub use lines::parse_line;
pub use file::{parse};
pub use types::{Value, Eri};
