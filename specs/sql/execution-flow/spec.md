# Feature: SQL Execution Flow

The `sql` command executes the statements of its input sequentially, by statement type (query, DML, DDL, execute). Per-statement progress is reported on stderr. Execution stops on the first error.

## Background

Statement splitting, comment handling, and script bodies are specified in `sql/statement-splitting`, `sql/comment-handling`, and `sql/script-body-splitting`. Each statement runs in input order.

## Scenarios

### Scenario: DDL statement outputs OK

* *GIVEN* a valid connection to Exasol
* *WHEN* the user runs `exapump sql 'CREATE TABLE t(id INT)'`
* *THEN* stderr MUST show a status line like `[1/1] CREATE TABLE t(id INT) ... OK`
* *AND* stderr MUST show a final summary like `1 statement executed, 0 failed`
* *AND* stdout MUST be empty
* *AND* the exit code MUST be 0

### Scenario: DML statement outputs row count

* *GIVEN* a valid connection to Exasol
* *WHEN* the user runs `exapump sql 'INSERT INTO t VALUES (1),(2)'`
* *THEN* stderr MUST show a status line like `[1/1] INSERT INTO t VALUES (1),(2) ... 2 rows affected`
* *AND* stdout MUST be empty
* *AND* the exit code MUST be 0

### Scenario: GRANT statement outputs OK

* *GIVEN* a valid connection to Exasol
* *WHEN* the user runs `exapump sql 'GRANT SELECT ON schema.t TO user1'`
* *THEN* stderr MUST show a status line ending with `OK`
* *AND* stdout MUST be empty
* *AND* the exit code MUST be 0

### Scenario: Multi-statement script executes sequentially

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input is `CREATE TABLE t(id INT); INSERT INTO t VALUES (1),(2); SELECT * FROM t`
* *WHEN* the command executes
* *THEN* stderr MUST show three status lines numbered `[1/3]`, `[2/3]`, `[3/3]`
* *AND* each status line MUST show the statement text and its outcome
* *AND* the SELECT result data MUST appear on stdout
* *AND* stderr MUST show a final summary `3 statements executed, 0 failed`
* *AND* the exit code MUST be 0

### Scenario: Multi-statement stops on first error

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input is `CREATE TABLE t(id INT); SELECT * FROM nonexistent; SELECT 1`
* *WHEN* the command executes
* *THEN* stderr MUST show `[1/3] CREATE TABLE t(id INT) ... OK`
* *AND* stderr MUST show the error for statement 2
* *AND* the third statement MUST NOT be executed
* *AND* stderr MUST show a final summary like `2 statements executed, 1 failed`
* *AND* the exit code MUST be non-zero

### Scenario: Status line truncates long SQL

* *GIVEN* a SQL statement longer than 60 characters
* *WHEN* the command prints the status line to stderr
* *THEN* the statement text in the status line SHOULD be truncated with `...`
* *AND* the full statement MUST still be sent to Exasol unmodified

### Scenario: EXECUTE SCRIPT with RETURNS TABLE displays a result set

* *GIVEN* a valid connection to Exasol and a script `S.HELLO` that exists with `RETURNS TABLE` returning at least one row
* *WHEN* the user runs `exapump sql 'EXECUTE SCRIPT "S"."HELLO"()'`
* *THEN* the statement MUST be classified as `Execute` and the command MUST execute the script via `conn.execute` (not `execute_update`)
* *AND* stdout MUST contain the result rows in the chosen output format
* *AND* stderr MUST show a status line ending with `N rows` where N is the result row count
* *AND* the exit code MUST be 0

### Scenario: EXECUTE SCRIPT without a result set displays OK

* *GIVEN* a valid connection to Exasol and a script `S.NOOP` that exists with no `RETURNS TABLE` clause
* *WHEN* the user runs `exapump sql 'EXECUTE SCRIPT "S"."NOOP"()'`
* *THEN* the statement MUST be classified as `Execute`
* *AND* stderr MUST show a status line ending with ` OK`
* *AND* stdout MUST be empty and the exit code MUST be 0

### Scenario: Input containing only comments yields no statements

* *GIVEN* the SQL input is `-- just a comment\n/* another */\n`
* *WHEN* the command executes
* *THEN* the command MUST fail with an error message `No SQL statements to execute`
* *AND* no connection attempt MUST be made
* *AND* the exit code MUST be non-zero
