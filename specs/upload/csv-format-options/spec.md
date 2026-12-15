# Feature: CSV Format Options

How `exapump upload` reads the layout of a CSV file: field delimiter, quoting, escaping, header row, NULL marker, and row separator. Each option has a CLI flag with a sensible default, except the row separator, which exapump detects from the file.

## Background

Default CSV parsing behavior: comma delimiter, double-quote quoting, first row treated as header, empty strings treated as NULL, row separator detected from the file's first line ending.

## Scenarios

### Scenario: Custom delimiter

* *GIVEN* a tab-separated file exists at `data.csv`
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --delimiter '\t'`
* *THEN* the command MUST parse the file using tab as the field delimiter
* *AND* the command MUST import all data rows into the target table

### Scenario: No header row

* *GIVEN* a CSV file exists without a header row
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --no-header`
* *THEN* the command MUST generate column names as `col_1`, `col_2`, ... `col_N`
* *AND* the command MUST import all rows into the target table

### Scenario: Custom quote character

* *GIVEN* a CSV file exists that uses single quotes for quoting
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --quote "'"`
* *THEN* the command MUST parse quoted fields using the single-quote character

### Scenario: Custom escape character

* *GIVEN* a CSV file exists that uses backslash as an escape character
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --escape '\'`
* *THEN* the command MUST interpret backslash as the escape character within quoted fields

### Scenario: Custom null value

* *GIVEN* a CSV file exists where the string `NULL` represents missing values
* *WHEN* the user runs `exapump upload data.csv --table schema.table --dsn <dsn> --null-value NULL`
* *THEN* the command MUST treat fields matching `NULL` as SQL NULL values during import

### Scenario: First line ending decides the row separator

* *GIVEN* a CSV file exists at the specified path
* *WHEN* exapump detects the file's row separator
* *THEN* exapump MUST use CRLF when the file's first line ends in CRLF
* *AND* exapump MUST use LF when the first line ends in LF, ends in CR only, or the file has no line ending
