# Feature: SQL Comment Handling

Comments and SQL hints in `sql` input are used only to classify a statement. The original statement text, including all comments and SQL hints, MUST reach Exasol byte-for-byte; comments never rewrite the SQL sent over the wire.

## Background

Statement classification uses the first SQL keyword AFTER any leading comments (`-- ...` line comments and `/* ... */` block comments) are skipped, but the original text is preserved verbatim for execution.

## Scenarios

### Scenario: Line comment is stripped from piped input

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input piped on stdin is `-- this is a comment\nSELECT 1`
* *WHEN* the command executes
* *THEN* the statement MUST be classified as a query using the keyword after the comment
* *AND* the statement sent to Exasol MUST be the original input including the leading comment, verbatim
* *AND* stderr MUST show a status line like `[1/1] -- this is a comment ... 1 rows` and the exit code MUST be 0

### Scenario: Trailing line comment on a statement is stripped

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input is `SELECT 1 -- trailing comment\n; SELECT 2`
* *WHEN* the command executes
* *THEN* the command MUST produce exactly 2 statements, both classified as queries
* *AND* the first statement sent to Exasol MUST be `SELECT 1 -- trailing comment` preserved verbatim including the trailing comment
* *AND* the second statement MUST be `SELECT 2`

### Scenario: Block comment spanning lines is stripped

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input is `/* multi\nline\ncomment */ SELECT 1`
* *WHEN* the command executes
* *THEN* the statement MUST be classified as a query using the keyword after the block comment
* *AND* the statement sent to Exasol MUST be the original input including the block comment, verbatim
* *AND* the exit code MUST be 0

### Scenario: SELECT prefixed with a block-comment hint executes as a query and preserves the hint

* *GIVEN* a valid connection to Exasol
* *WHEN* the user runs `exapump sql '/*snapshot execution*/ SELECT 1'`
* *THEN* the statement MUST be classified as a query
* *AND* the statement sent to Exasol MUST include the `/*snapshot execution*/` text verbatim
* *AND* stdout MUST contain the result row and stderr MUST show a status line ending with `1 rows`
* *AND* the exit code MUST be 0

### Scenario: SELECT prefixed with a line-comment hint executes as a query and preserves the hint

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input is `-- hint: snapshot execution\nSELECT 1`
* *WHEN* the command executes
* *THEN* the statement MUST be classified as a query
* *AND* the statement sent to Exasol MUST include the leading line comment verbatim
* *AND* the exit code MUST be 0

### Scenario: Comments are preserved in the SQL sent to Exasol

* *GIVEN* a valid connection to Exasol
* *AND* the SQL input contains line comments, block comments, and SQL hints
* *WHEN* the command executes a statement
* *THEN* the text sent to Exasol MUST be the original statement text byte-for-byte (after splitting on top-level semicolons), including all comments and hints
* *AND* comments MUST be used only to determine the statement type, not to rewrite the SQL

### Scenario: Comment-like sequence inside a string literal is preserved

* *GIVEN* the SQL input is `SELECT '-- not a comment' AS val`
* *WHEN* the command executes
* *THEN* the statement sent to Exasol MUST retain the `-- not a comment` text inside the string literal
* *AND* the command MUST produce exactly 1 statement
