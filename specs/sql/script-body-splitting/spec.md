# Feature: SQL Script Body Splitting

The `sql` command treats a `CREATE … SCRIPT … AS` body as one statement up to a line containing only `/`, the exaplus terminator. Semicolons inside the body do not split it.

## Background

A `CREATE … SCRIPT … AS` body is treated as one statement up to a line containing only `/` (the exaplus terminator); semicolons inside the body do not split it. The terminator line is not part of the statement text.

## Scenarios

### Scenario: CREATE SCRIPT body with internal semicolons is one statement

* *GIVEN* the SQL input is a `CREATE OR REPLACE LUA SCRIPT TEST.HELLO() RETURNS TABLE AS` block whose body contains `local x = 1;` and other internal semicolons, terminated by a line containing only `/`
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 1 statement
* *AND* the internal semicolons in the script body MUST NOT split the statement

### Scenario: Lone slash terminator is excluded from the script statement text

* *GIVEN* the SQL input is a `CREATE … SCRIPT … AS` block terminated by a line containing only `/`
* *WHEN* the command splits statements
* *THEN* the emitted statement text MUST NOT contain the terminating lone `/` line
* *AND* the emitted statement text MUST end with the last line of the script body

### Scenario: CREATE SCRIPT block mixed with regular statements

* *GIVEN* the SQL input contains a regular statement, then a `CREATE … SCRIPT … AS` block terminated by a lone `/` line, then a further regular statement
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 3 statements
* *AND* the script block MUST be a single statement with its internal semicolons preserved, while the surrounding regular statements split on their top-level semicolons

### Scenario: PYTHON3 ADAPTER SCRIPT header is recognised

* *GIVEN* the SQL input is a `CREATE OR REPLACE PYTHON3 ADAPTER SCRIPT schema.name() AS` block whose body contains internal semicolons, terminated by a lone `/` line
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 1 statement
* *AND* the multi-keyword header `PYTHON3 ADAPTER SCRIPT` MUST be recognised so the body is treated as a script body

### Scenario: CREATE SCRIPT without AS before semicolon does not enter script-body mode

* *GIVEN* the SQL input contains the tokens `CREATE` and `SCRIPT` but reaches a top-level semicolon before any `AS` keyword, followed by a second statement
* *WHEN* the command splits statements
* *THEN* it MUST split on the top-level semicolon as usual and produce exactly 2 statements

### Scenario: Lone slash terminator on a CRLF line ends the script body

* *GIVEN* the SQL input uses CRLF line endings and holds two `CREATE … SCRIPT … AS` blocks, each terminated by a line containing only `/`, followed by a regular statement
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 3 statements
* *AND* neither script statement MUST contain its terminating `/` line or end with `\r`
* *AND* the lines inside each script body MUST keep their `\r\n` line endings

### Scenario: Lone slash followed by a final carriage return ends the script body

* *GIVEN* the SQL input is a `CREATE … SCRIPT … AS` block with CRLF line endings whose last line is `/` followed by `\r` and the end of input
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 1 statement
* *AND* the statement MUST NOT contain the `/` line or end with `\r`

### Scenario: CRLF batch with script bodies runs every statement

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input piped on stdin uses CRLF line endings and holds two `CREATE … SCRIPT … AS` blocks, each terminated by a lone `/` line, followed by a `COMMENT ON SCHEMA` statement
* *WHEN* the command executes
* *THEN* stderr MUST show three status lines numbered `[1/3]`, `[2/3]`, `[3/3]`
* *AND* both scripts MUST exist in the database and the schema comment MUST be set
* *AND* the exit code MUST be 0
