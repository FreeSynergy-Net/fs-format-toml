//! Reading the text into the typed struct of the caller.
//!
//! Pattern: Facade over the foreign `toml` crate with a fail-closed check of the first key in front.

use serde::de::DeserializeOwned;

use crate::{FIRST_KEY_REASON, FIT_REASON, TEXT_MAX, TOO_LONG_REASON, TomlRefused};

/// Reads `text` into `T` after the format check.
///
/// `format` is the value the first key `format` must have (`fs-seats/1`).
///
/// # Errors
/// [`TomlRefused`]: the text is longer than [`TEXT_MAX`] (checked before anything is read), the first key is not `format` with the expected value, or the text does not fit `T` (an unknown field, a
/// missing field, a wrong type, a duplicate key).
pub fn parse_toml<T: DeserializeOwned>(text: &str, format: &str) -> Result<T, TomlRefused> {
    if text.len() > TEXT_MAX {
        return Err(TomlRefused {
            reason: TOO_LONG_REASON,
        });
    }
    let first = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'));
    let expected = format!("format = \"{format}\"");
    if first != Some(expected.as_str()) {
        return Err(TomlRefused {
            reason: FIRST_KEY_REASON,
        });
    }
    toml::from_str(text).map_err(|_| TomlRefused { reason: FIT_REASON })
}
