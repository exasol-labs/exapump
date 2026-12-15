# Verification Report: fix-upload-csv-crlf-row-separator

## Verdict

| Result | Details |
|--------|---------|
| **PASS** | CRLF CSV files import without a trailing carriage return in the last column; dry run prints the detected row separator; exarrow-rs is at 0.34.3 |
| Code review | 3 findings — 3 fixed |

| Check | Status |
|-------|--------|
| Build | ✓ |
| Tests | ✓ |
| Lint | ✓ |
| Format | ✓ |
| Scenario Coverage | ✓ |
| Manual Tests | ✓ |

## Test Evidence

### Coverage

| Type | Coverage % |
|------|------------|
| Unit | not measured |
| Integration | not measured |

### Test Results

| Type | Run | Passed | Ignored |
|------|-----|--------|---------|
| Unit | 361 | 361 | 0 |
| Integration | 204 | 203 | 1 |

The ignored test is `wait_dumps_logs_when_container_crashes` in `tests/wait_test.rs`. It predates this plan and is unchanged.

### Manual Tests

| Test | Result |
|------|--------|
| Upload a CRLF CSV (`ORDER_ID,STATUS\r\n1,delivered\r\n`) to Exasol 2025.2.0, then `SELECT LENGTH("STATUS")` | ✓ `Imported 1 rows`, `LEN` = 9 |
| `exapump upload o.csv --table CRLF_MANUAL.ORDERS --dsn x --dry-run` on the same file | ✓ first line `Row separator: CRLF` |

## Tool Evidence

### Linter

```
cargo clippy --all-targets: exit 0, 0 warnings
```

### Formatter

```
cargo fmt --all --check: exit 0, no changes
```

## Scenario Coverage

| Domain | Feature | Scenario | Test Location | Test Name | Passes |
|--------|---------|----------|---------------|-----------|--------|
| upload | csv-import | Dry-run shows inferred schema from CSV | `tests/csv_test.rs` | `csv_dry_run_shows_inferred_schema`, `csv_dry_run_crlf_shows_row_separator` | Pass |
| upload | csv-import | Upload CSV file with CRLF line endings | `tests/csv_test.rs` | `exasol_csv_import_crlf_strips_carriage_return` | Pass |
| upload | csv-import | First line ending decides the row separator | `src/commands/upload.rs` | `detect_row_separator_from_first_line`, `detect_row_separator_reads_only_the_prefix` | Pass |

## Notes

- With the `row_separator` call removed, `exasol_csv_import_crlf_strips_carriage_return` fails against Exasol, so the test reproduces issue #52.
- exarrow-rs 0.34.2 → 0.34.3 was a user request added to this plan. The lockfile also moves transitive `windows-sys` references from 0.59.0 to 0.61.2.
