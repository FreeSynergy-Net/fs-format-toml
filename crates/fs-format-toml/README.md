# fs-format-toml

The one reader of the TOML text of files that start with their format key (`format = "fs-seats/1"`): the seat file, the seat record file, the signed plan. It reads TEXT only. Where the text comes from (a trusted path, a handle, a size bound, a verified signature) is the caller's business and stays outside this crate.

`parse_toml::<T>(text, format)` requires the first line that is not blank and not a `#` comment to be exactly `format = "<format>"`, then reads the text into the typed struct `T` of the caller; a text longer than `TEXT_MAX` (1 MiB) is refused before anything is read (a file read has its own, smaller bound in the caller); anything else is refused as a whole with a `TomlRefused` that carries a plain reason and no value of the text. The struct of the caller says `#[serde(deny_unknown_fields)]` and uses neither `flatten` nor untagged enums (both switch the strictness off silently).

Developed with AI participation (Claude Code, Anthropic).
