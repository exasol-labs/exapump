# Intent: fix-upload-csv-crlf-row-separator

Fix issue #52: `exapump upload` loads a CSV with CRLF line endings and leaves a trailing carriage return in every value of the last column.

## Interview

- Q: How should exapump pick the row separator for a CSV upload?
  A: Auto-detect only: read the file's first line ending. CRLF sends `ROW SEPARATOR = 'CRLF'`, anything else sends LF. No new flag.
  Rejected: auto-detect plus a `--row-separator auto|lf|crlf|cr` override flag; a `--row-separator lf|crlf` flag with default `lf`
- Q: What should happen with files whose line endings are mixed (some CRLF, some LF)?
  A: The first line ending decides. Mixed files are out of scope. No full-file scan.
  Rejected: scan the whole file and exit non-zero on mixed endings
- Q: Should `exapump upload --dry-run` on a CSV print the detected line ending?
  A: Yes, print it, for example `Row separator: CRLF`.
  Rejected: keep the dry-run output unchanged

## Directions

- [D1] A file with no line ending, or with CR-only endings, is treated as LF; CR-only files are rare and the issue does not name them.
- [D2] The detected separator is passed to exarrow-rs `CsvImportOptions::row_separator`, so Exasol's IMPORT drops the carriage return; exapump does not rewrite the file.
- [D3] Detection checks the byte before the first `
` within the first 64 KiB, ignoring CSV quoting; a quoted header field with an embedded newline is out of scope, and the cap bounds memory for files without `
`.
