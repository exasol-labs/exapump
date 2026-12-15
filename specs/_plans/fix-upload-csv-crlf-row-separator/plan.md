# Plan: fix-upload-csv-crlf-row-separator

## Summary

`exapump upload` detects a CSV file's line ending from its first line and passes the matching row separator to Exasol's IMPORT, so CRLF files no longer leave a carriage return in the last column. The dry run prints the detected row separator.

## Context

- Issue #52: a CRLF CSV loads with success and the right row count, but every value in the last column ends in `\r`, so `WHERE STATUS = 'delivered'` finds nothing.
- Python's `csv` module writes CRLF by default, so these files are common.
- exarrow-rs 0.34.2 `CsvImportOptions` has `row_separator(RowSeparator)`, defaulting to LF, and emits it as `ROW SEPARATOR = '<sep>'` in the IMPORT statement. `src/commands/upload.rs` never sets it.
- exarrow-rs exports the import enum as `exarrow_rs::ImportRowSeparator`.

## Features

| Feature | Status | Spec |
|---------|--------|------|
| CSV Import | CHANGED | `upload/csv-import/spec.md` |

## Impact

- CSV files with CRLF line endings now load without a trailing carriage return in the last column. LF files load as before.
- `exapump upload --dry-run` on a CSV prints one extra line, `Row separator: LF` or `Row separator: CRLF`. Scripts that parse dry-run output exactly see a new line.
- No new flag. Files with mixed line endings follow their first line.

## Dead Code Removal

None.

## Verification

### Scenario Coverage

| Scenario | Test Type | Test Location | Test Name |
|----------|-----------|---------------|-----------|
| Dry-run shows inferred schema from CSV | Integration | `tests/csv_test.rs` | `csv_dry_run_shows_inferred_schema` (asserts `Row separator: LF`), `csv_dry_run_crlf_shows_row_separator` (asserts `Row separator: CRLF`) |
| Upload CSV file with CRLF line endings | Integration | `tests/csv_test.rs` | `exasol_csv_import_crlf_strips_carriage_return` |
| First line ending decides the row separator | Unit | `src/commands/upload.rs` | `detect_row_separator_from_first_line` |

The Exasol test writes `ORDER_ID,STATUS\r\n1,delivered\r\n2,cancelled\r\n`, uploads it, and asserts `SELECT COUNT(*) ... WHERE STATUS = 'delivered'` returns 1 and `INSTR(STATUS, CHR(13))` is 0 for every row.

### Manual Testing

| Feature | Command | Expected Output |
|---------|---------|-----------------|
| CSV Import | `printf 'ORDER_ID,STATUS\r\n1,delivered\r\n' > /tmp/o.csv && cargo run -- upload /tmp/o.csv --table T.ORDERS --dsn 'exasol://sys:exasol@localhost:8563?tls=true&validateservercertificate=0' && cargo run -- sql "SELECT LENGTH(STATUS) FROM T.ORDERS" --dsn '<same>'` | `Imported 1 rows`, then `9` |
| CSV Import | `cargo run -- upload /tmp/o.csv --table T.ORDERS --dsn x --dry-run` | Output contains `Row separator: CRLF` |

### Checklist

| Step | Command | Expected |
|------|---------|----------|
| Build | `cargo build` | Exit 0 |
| Test | `cargo test` | 0 failures |
| Lint | `cargo clippy --all-targets` | 0 warnings |
| Format | `cargo fmt --check` | No changes |
