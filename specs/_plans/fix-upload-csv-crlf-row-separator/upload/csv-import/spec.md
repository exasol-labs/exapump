# Feature: CSV Import

Upload a single CSV file into an Exasol table, with automatic table creation from schema inference and dry-run schema preview. CSV format options (delimiter, quoting, header, null values) are configurable via CLI flags with sensible defaults.

<!-- DELTA:CHANGED -->
## Background

exapump connects to Exasol via exarrow-rs using the DSN provided by `--dsn` or `EXAPUMP_DSN`. File format is detected from the file extension (`.csv`). Schema inference is performed by exarrow-rs via `infer_schema_from_csv()`, which samples rows to determine Exasol column types. The upload command is async.

Default CSV parsing behavior: comma delimiter, double-quote quoting, first row treated as header, empty strings treated as NULL, row separator detected from the file's first line ending.
<!-- /DELTA:CHANGED -->

## Scenarios

<!-- DELTA:CHANGED -->
### Scenario: Dry-run shows inferred schema from CSV

* *GIVEN* a CSV file with a header row exists at the specified path
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --dry-run`
* *THEN* the command MUST print the column names and Exasol types inferred from CSV row sampling
* *AND* the command MUST print the detected row separator as `Row separator: LF` or `Row separator: CRLF`
* *AND* the command MUST print the planned CREATE TABLE DDL statement
* *AND* the command MUST NOT connect to Exasol or modify any data
* *AND* the command MUST exit with code 0
<!-- /DELTA:CHANGED -->

<!-- DELTA:NEW -->
### Scenario: Upload CSV file with CRLF line endings

* *GIVEN* a CSV file with a header row whose lines end in CRLF exists at the specified path
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn>`
* *THEN* the command MUST import all data rows into the target table
* *AND* the values in the last column of the target table MUST NOT end in a carriage return
* *AND* the command MUST exit with code 0
<!-- /DELTA:NEW -->

<!-- DELTA:NEW -->
### Scenario: First line ending decides the row separator

* *GIVEN* a CSV file exists at the specified path
* *WHEN* exapump detects the file's row separator
* *THEN* exapump MUST use CRLF when the file's first line ends in CRLF
* *AND* exapump MUST use LF when the first line ends in LF, ends in CR only, or the file has no line ending
<!-- /DELTA:NEW -->
