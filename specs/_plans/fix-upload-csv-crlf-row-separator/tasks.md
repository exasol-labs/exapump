# Tasks: fix-upload-csv-crlf-row-separator

- [x] Bump exarrow-rs to 0.34.3 (user request alongside this plan)
- [x] Unit: `detect_row_separator_from_first_line` covers CRLF, LF, CR-only, no line ending, and the 64 KiB cap (Scenario: First line ending decides the row separator)
- [x] Dry run prints `Row separator: LF|CRLF`: extend `csv_dry_run_shows_inferred_schema`, add `csv_dry_run_crlf_shows_row_separator` (Scenario: Dry-run shows inferred schema from CSV)
- [x] CSV import passes the detected separator: `exasol_csv_import_crlf_strips_carriage_return` (Scenario: Upload CSV file with CRLF line endings)
- [x] Verification checklist: build, test, clippy, fmt
