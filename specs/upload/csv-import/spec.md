# Feature: CSV Import

Upload a single CSV file into an Exasol table, with automatic table creation from schema inference and dry-run schema preview. CSV format options (delimiter, quoting, header, null values) are configurable via CLI flags with sensible defaults.

## Background

exapump connects to Exasol via exarrow-rs using the DSN provided by `--dsn` or `EXAPUMP_DSN`. File format is detected from the file extension (`.csv`). Schema inference is performed by exarrow-rs via `infer_schema_from_csv()`, which samples rows to determine Exasol column types. The upload command is async.

CSV parsing defaults and options are specified in `upload/csv-format-options`.

## Scenarios

### Scenario: Upload CSV file to existing table

* *GIVEN* a CSV file with a header row exists at the specified path
* *AND* the target table already exists in Exasol with a compatible schema
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn>`
* *THEN* the command MUST import all data rows from the CSV file into the target table
* *AND* the command MUST print the number of rows imported
* *AND* the command MUST exit with code 0

### Scenario: Upload CSV file with auto table creation

* *GIVEN* a CSV file with a header row exists at the specified path
* *AND* the target table does not exist in Exasol
* *WHEN* the user runs `exapump upload data.csv --table schema.new_table --dsn <dsn>`
* *THEN* the command MUST create the target table with schema inferred from CSV row sampling
* *AND* the command MUST import all data rows and print the number of rows imported
* *AND* the command MUST exit with code 0

### Scenario: Dry-run shows inferred schema from CSV

* *GIVEN* a CSV file with a header row exists at the specified path
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --dry-run`
* *THEN* the command MUST print the column names and Exasol types inferred from CSV row sampling
* *AND* the command MUST print the detected row separator as `Row separator: LF` or `Row separator: CRLF`
* *AND* the command MUST print the planned CREATE TABLE DDL statement
* *AND* the command MUST NOT connect to Exasol or modify any data
* *AND* the command MUST exit with code 0

### Scenario: CSV file not found

* *GIVEN* the specified CSV file path does not exist
* *WHEN* the user runs `exapump upload missing.csv --table schema.table --dsn <dsn>`
* *THEN* the command MUST exit with a non-zero code
* *AND* stderr MUST contain the file path that was not found

### Scenario: Empty CSV file

* *GIVEN* a CSV file exists but contains only a header row and no data rows
* *WHEN* the user runs `exapump upload empty.csv --table schema.table --dsn <dsn>`
* *THEN* the command MUST exit with a non-zero code
* *AND* stderr MUST indicate that the file contains no data rows

### Scenario: Upload CSV file with CRLF line endings

* *GIVEN* a CSV file with a header row whose lines end in CRLF exists at the specified path
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn>`
* *THEN* the command MUST import all data rows into the target table
* *AND* the values in the last column of the target table MUST NOT end in a carriage return
* *AND* the command MUST exit with code 0
