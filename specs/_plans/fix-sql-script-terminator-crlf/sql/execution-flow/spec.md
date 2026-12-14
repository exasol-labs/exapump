# Feature: SQL Execution Flow

The `sql` command splits input into individual statements, classifies them by type (query, DML, DDL, execute), and executes them sequentially. Per-statement progress is reported on stderr. Execution stops on the first error. The original statement text — including all comments and SQL hints — MUST reach Exasol byte-for-byte; comments are used only to determine the statement type, never to rewrite the SQL sent over the wire.

## Background

SQL input may contain multiple semicolon-separated statements. Statements are split respecting quoted strings (single quotes for values, double quotes for identifiers) AND comments (`-- ...` line comments and `/* ... */` block comments). Empty statements (bare semicolons, trailing semicolons) are silently skipped. A `CREATE … SCRIPT … AS` body is treated as one statement up to a line containing only `/` (the exaplus terminator); semicolons inside the body do not split it. Statement classification uses the first SQL keyword AFTER any leading comments are skipped, but the original text is preserved verbatim for execution.

## Scenarios

<!-- DELTA:NEW -->
### Scenario: Lone slash terminator on a CRLF line ends the script body

* *GIVEN* the SQL input uses CRLF line endings and holds two `CREATE … SCRIPT … AS` blocks, each terminated by a line containing only `/`, followed by a regular statement
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 3 statements
* *AND* neither script statement MUST contain its terminating `/` line or end with `\r`
* *AND* the lines inside each script body MUST keep their `\r\n` line endings
<!-- /DELTA:NEW -->

<!-- DELTA:NEW -->
### Scenario: Lone slash followed by a final carriage return ends the script body

* *GIVEN* the SQL input is a `CREATE … SCRIPT … AS` block with CRLF line endings whose last line is `/` followed by `\r` and the end of input
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 1 statement
* *AND* the statement MUST NOT contain the `/` line or end with `\r`
<!-- /DELTA:NEW -->

<!-- DELTA:NEW -->
### Scenario: CRLF batch with script bodies runs every statement

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input piped on stdin uses CRLF line endings and holds two `CREATE … SCRIPT … AS` blocks, each terminated by a lone `/` line, followed by a `COMMENT ON SCHEMA` statement
* *WHEN* the command executes
* *THEN* stderr MUST show three status lines numbered `[1/3]`, `[2/3]`, `[3/3]`
* *AND* both scripts MUST exist in the database and the schema comment MUST be set
* *AND* the exit code MUST be 0
<!-- /DELTA:NEW -->
