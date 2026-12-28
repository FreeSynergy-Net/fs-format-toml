//! The one reader of TOML text that starts with its format key.
//!
//! Pattern: Facade over the foreign `toml` crate (used unchanged, no default features) with a fail-closed check in front: the
//! first key must be `format` with the expected value, then the text is read into a TYPED struct of the caller. The caller's
//! struct must say `#[serde(deny_unknown_fields)]` and must not use `flatten` or untagged enums (both switch the strictness off
//! silently). Text that does not read is refused AS A WHOLE; nothing here has a default, and no file or path is touched.

mod read;
mod refused;

pub use read::parse_toml;
pub use refused::{FIRST_KEY_REASON, FIT_REASON, TEXT_MAX, TOO_LONG_REASON, TomlRefused};
