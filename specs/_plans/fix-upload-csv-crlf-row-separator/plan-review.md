# Plan Review Findings: fix-upload-csv-crlf-row-separator

## Summary
- Axes checked: 4/4
- Total findings: 4 (Blockers: 0, Findings: 4)
- Intent Fidelity blockers: 0

## Intent Fidelity
no objection — axis checked: issue #52 asks first to "Strip the carriage return", and the plan does this through `ROW SEPARATOR = 'CRLF'` (D2, the new "Upload CSV file with CRLF line endings" scenario). The issue also says "`--dry-run` ... does not mention it", and the changed dry-run scenario covers that. Leaving out a flag and leaving out mixed-ending handling are interview answers. The extra dry-run line was agreed in the interview.

## Feasibility

#### [NFR_IGNORED] FINDINGS
- Location: intent.md § Directions [D1]; plan.md § Impact
- Issue: The plan does not limit how much of the file the detection reads. A plain `read_line`/`read_until(b'\n')` holds the whole first line in memory. D1 makes "no line ending" a supported case, so for a large file with no `\n` (or a CR-only file, which also has no `\n`) the detection reads the whole file into memory before the import begins.
- Fix: Add a sentence to D1: "Detection reads at most a fixed prefix (for example 64 KiB) through a buffered reader. If no `\n` appears in that prefix, the separator is LF."

#### [UNSTATED_ASSUMPTION] FINDINGS
- Location: intent.md § Directions; upload/csv-import/spec.md § Scenario: First line ending decides the row separator
- Issue: The plan does not say whether "first line" means the first `\n` byte or the end of the first CSV record. A quoted header field can contain a newline, as in `"a\nb",c\r\n`. Then the first `\n` has `b` before it rather than `\r`, so a byte scan picks LF and the bug comes back for that file.
- Fix: Add a direction stating that detection checks the byte before the first `\n` in the file, ignoring CSV quoting, and that a quoted header with an embedded newline is accepted as out of scope.

#### [HIDDEN_DEPENDENCY] FINDINGS
- Location: plan.md § Context
- Issue: Context lists `exarrow_rs::ImportRowSeparator`, but the plan never says this is the type that `CsvImportOptions::row_separator` takes. I checked this in exarrow-rs 0.34.2. `src/import/csv.rs` uses `crate::query::import::RowSeparator`, and `lib.rs` re-exports that same type as `ImportRowSeparator`. `exarrow_rs::RowSeparator` is the export enum and will not compile in this call.
- Fix: In plan.md § Context, write "pass `exarrow_rs::ImportRowSeparator` (not `exarrow_rs::RowSeparator`, which is the export enum) to `CsvImportOptions::row_separator`".

## Requirement Quality

#### [AMBIGUOUS_REQUIREMENT] FINDINGS
- Location: upload/csv-import/spec.md § Scenario: First line ending decides the row separator; plan.md § Scenario Coverage
- Issue: "*WHEN* exapump detects the file's row separator" names an internal step, not something the user does. Only the unit test `detect_row_separator_from_first_line` covers it. The CR-only and no-line-ending cases are never checked through the CLI, although the dry-run line makes them visible.
- Fix: Change the WHEN step to "the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --dry-run`". Change the THEN steps to the printed `Row separator: CRLF` / `Row separator: LF`. Add integration tests to `tests/csv_test.rs` for a CR-only file and for a header-only file with no line ending. These need no database. Optionally keep the unit test.

## Design Depth
no objection — axis checked: the change adds one pure detection function in `src/commands/upload.rs` and one builder call. It adds no new module or interface, and inference and import keep one shared option path. intent.md has no `ADR: yes` directions. None of the accepted ADRs in `specs/_decision/` (001–007) covers CSV upload. The architecture keeps the same components, boundaries, and data flows. `specs/architecture.md` describes upload as "prints the schema and DDL on `--dry-run`", and that summary still holds with the one extra line, so the plan needs no architecture delta. `speq plan validate` passes; it gives only a non-blocking warning about the number of AND steps in the dry-run scenario.
