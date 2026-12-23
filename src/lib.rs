#![doc = include_str!("../README.md")]
#![no_std]

use core::fmt::{Display, Formatter, Result};

const DEFAULT_NONE_DISPLAY: &str = "";

/// A [`Display`] helper that renders [`Option<T>`] when it has a
/// value, while rendering a fallback otherwise.
///
/// [`None`] is displayed as an empty string by default.
///
/// Use [`DisplayOption::none`] to choose a different fallback.
pub struct DisplayOption<'a, T, E> {
    option: &'a Option<T>,
    none: E,
}

impl<'a, T: Display> DisplayOption<'a, T, &'static str> {
    /// Creates a new [`DisplayOption`] for the given option, using an empty
    /// string for [`None`].
    #[must_use]
    pub fn new(option: &'a Option<T>) -> Self {
        Self {
            option,
            none: DEFAULT_NONE_DISPLAY,
        }
    }
}

impl<'a, T: Display, E: Display> DisplayOption<'a, T, E> {
    /// Returns a new [`DisplayOption`] with a custom [`None`] value.
    #[must_use]
    pub fn none<E2: Display>(self, none: E2) -> DisplayOption<'a, T, E2> {
        DisplayOption {
            option: self.option,
            none,
        }
    }
}

impl<T: Display, E: Display> Display for DisplayOption<'_, T, E> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match &self.option {
            None => <E as Display>::fmt(&self.none, f),
            Some(v) => <T as Display>::fmt(v, f),
        }
    }
}

/// Convenience methods for formatting [`Option<T>`] values using
/// [`DisplayOption`].
pub trait DisplayOptionExt<T> {
    /// Formats this [`Option<T>`] as a [`DisplayOption`].
    #[must_use]
    fn display<'a>(&'a self) -> DisplayOption<'a, T, &'static str>;
}

impl<T: Display> DisplayOptionExt<T> for Option<T> {
    fn display<'a>(&'a self) -> DisplayOption<'a, T, &'static str> {
        DisplayOption::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate alloc;

    use alloc::string::ToString;

    #[test]
    fn basic_test() {
        assert_eq!(None::<u32>.display().to_string(), "");
        assert_eq!(Some(1234).display().to_string(), "1234");
        assert_eq!(Some("nice").display().to_string(), "nice");
    }

    #[test]
    fn none_test() {
        assert_eq!(None::<u32>.display().none("n/a").to_string(), "n/a");
        assert_eq!(Some(1234).display().none("n/a").to_string(), "1234");
        assert_eq!(Some("nice").display().none("n/a").to_string(), "nice");

        struct FourtyTwo;

        impl Display for FourtyTwo {
            fn fmt(&self, f: &mut Formatter<'_>) -> Result {
                42.fmt(f)
            }
        }

        assert_eq!(None::<u32>.display().none(FourtyTwo).to_string(), "42");
        assert_eq!(Some(1234).display().none(FourtyTwo).to_string(), "1234");
        assert_eq!(Some("nice").display().none(FourtyTwo).to_string(), "nice");
    }
}
