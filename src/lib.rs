#![doc = include_str!("../README.md")]

/// A [std::fmt::Display] helper that renders [Option<T>] only when it has a value.
///
/// [None] is displayed as an empty string.
pub struct OptionDisplay<'a, T>(&'a Option<T>);

impl<T: std::fmt::Display> std::fmt::Display for OptionDisplay<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            None => Ok(()),
            Some(v) => <T as std::fmt::Display>::fmt(v, f),
        }
    }
}

/// Extension trait for [Option<T>].
pub trait OptionExt<T> {
    /// Returns a [std::fmt::Display] wrapper for this option.
    fn display<'a>(&'a self) -> OptionDisplay<'a, T>;
}

impl<T: std::fmt::Display> OptionExt<T> for Option<T> {
    fn display<'a>(&'a self) -> OptionDisplay<'a, T> {
        OptionDisplay(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_test() {
        assert_eq!(None::<u32>.display().to_string(), "");
        assert_eq!(Some(1234).display().to_string(), "1234");
        assert_eq!(Some("nice").display().to_string(), "nice");
    }
}
