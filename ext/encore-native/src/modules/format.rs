//! `Format`: text helpers.

use nsh_core::prelude::*;

/// Text helpers.
#[module]
pub struct Format;

// A module: `Format.times(3)`. The struct's doc comment is the module's in
// TS (`#[module]` on it and on this block).
#[module]
impl Format {
    /// "once", "twice", "3 times".
    pub fn times(count: u32) -> String {
        match count {
            1 => "once".to_owned(),
            2 => "twice".to_owned(),
            n => format!("{n} times"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Format;

    #[test]
    fn times() {
        assert_eq!(Format::times(1), "once");
        assert_eq!(Format::times(2), "twice");
        assert_eq!(Format::times(5), "5 times");
    }
}
