//! Rows of the one TOML text reader: the `format` key first, typed and strict.
//!
//! Pattern: Test rows.

use fs_format_toml::{
    FIRST_KEY_REASON, FIT_REASON, TEXT_MAX, TOO_LONG_REASON, TomlRefused, parse_toml,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Typed {
    #[allow(dead_code, reason = "checked by the reader")]
    format: String,
    count: u32,
}

fn reason(text: &str, format: &str) -> &'static str {
    parse_toml::<Typed>(text, format).map_or_else(|TomlRefused { reason }| reason, |_| "read")
}

#[test]
fn a_text_with_its_format_first_and_exact_fields_reads() {
    let typed: Typed = parse_toml("# a comment\nformat = \"x/1\"\ncount = 3\n", "x/1").unwrap();
    assert_eq!(typed.count, 3);
}

#[test]
fn the_format_must_be_the_first_key_and_the_expected_one() {
    for (text, why) in [
        ("count = 3\nformat = \"x/1\"\n", "format late"),
        ("format = \"x/2\"\ncount = 3\n", "another format"),
        ("count = 3\n", "no format"),
        ("", "empty"),
        ("# only a comment\n", "only a comment"),
        (
            "format = \"x/1\" # late note\ncount = 3\n",
            "a trailing comment is not the exact line",
        ),
    ] {
        assert_eq!(reason(text, "x/1"), FIRST_KEY_REASON, "{why}");
    }
}

#[test]
fn an_unknown_field_a_missing_field_a_wrong_type_and_a_duplicate_key_refuse_the_whole_text() {
    for text in [
        "format = \"x/1\"\ncount = 3\nextra = 1\n",
        "format = \"x/1\"\n",
        "format = \"x/1\"\ncount = \"3\"\n",
        "format = \"x/1\"\ncount = -1\n",
        "format = \"x/1\"\ncount = 1\ncount = 2\n",
    ] {
        assert_eq!(reason(text, "x/1"), FIT_REASON, "{text:?}");
    }
}

#[test]
fn the_reason_carries_no_value_of_the_text() {
    let secret = "format = \"x/1\"\ncount = \"hunter2\"\n";
    let refused = parse_toml::<Typed>(secret, "x/1").unwrap_err();
    assert!(!format!("{refused:?}").contains("hunter2"));
}

#[test]
fn a_text_over_the_bound_is_refused_before_it_is_read() {
    let filler = "#".repeat(TEXT_MAX);
    let long = format!("format = \"x/1\"\ncount = 3\n{filler}");
    assert_eq!(reason(&long, "x/1"), TOO_LONG_REASON);
    let head = "format = \"x/1\"\ncount = 3\n";
    let edge = format!("{head}{}", "#".repeat(TEXT_MAX - head.len()));
    assert_eq!(edge.len(), TEXT_MAX);
    assert_eq!(reason(&edge, "x/1"), "read");
}
