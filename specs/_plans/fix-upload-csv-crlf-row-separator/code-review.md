# Code Review Findings: fix-upload-csv-crlf-row-separator

## Summary
- Files reviewed: 4
- Total findings: 3

Checked and clean: the exarrow-rs bump to 0.34.3 (Cargo.lock changes only exarrow-rs and its transitive `windows-sys` 0.59.0 -> 0.61.2 references; no new dependency), scenario `///` titles match the spec delta verbatim, every plan scenario has a test, `cargo clippy --all-targets` exits 0 with no warnings, and both new unit tests pass.

## Findings

### src/commands/upload.rs

#### [TICKET_REFERENCE] Comment cites an issue number
- Location: line 40, doc comment on `detect_row_separator`
- Issue: `/// Issue #52: Exasol keeps the ...` adds a ticket reference to the code. Code guardrails forbid ticket references in code.
- Fix: In `src/commands/upload.rs`, replace the line `/// Issue #52: Exasol keeps the `\r` of a CRLF file in the last column unless IMPORT is told CRLF.` with `/// Exasol keeps the `\r` of a CRLF file in the last column unless IMPORT is told CRLF.`

#### [ERROR_WITHOUT_CONTEXT] I/O errors from row-separator detection omit the attempt and the path
- Location: lines 41-47, `detect_row_separator`
- Issue: `File::open(path)?` and `read_to_end(&mut prefix)?` pass up the bare `io::Error` (for example `Permission denied (os error 13)`), with no file path and no statement of the attempted action. The guardrails require an error to state what was attempted and the input.
- Fix: In `src/commands/upload.rs`, add `use anyhow::Context;` to the imports, and in `detect_row_separator` add `.with_context(|| format!("failed to read {} to detect its row separator", path.display()))` to the `File::open(path)` result and to the `read_to_end(&mut prefix)` result, before each `?`.

#### [REDUNDANT_IMPORT] Test module imports `ImportRowSeparator` twice
- Location: line 156, `mod tests`
- Issue: `use super::*;` already brings `ImportRowSeparator` into scope from the module's top-level `use exarrow_rs::ImportRowSeparator;`, so `use exarrow_rs::ImportRowSeparator;` in `mod tests` is dead.
- Fix: In `src/commands/upload.rs`, delete the line `use exarrow_rs::ImportRowSeparator;` inside `mod tests`.
