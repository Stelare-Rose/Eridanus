pub mod value;
pub mod lines;
pub mod file;

pub use value::{Value, parse_val};
pub use lines::parse_line;
pub use file::{Eri, parse};
