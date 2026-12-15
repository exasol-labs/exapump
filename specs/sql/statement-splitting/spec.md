# Feature: SQL Statement Splitting

The `sql` command splits its input into individual statements on top-level semicolons. Semicolons inside quoted strings and comments do not split, and the returned statement text is the input unchanged.

## Background

SQL input may contain multiple semicolon-separated statements. Statements are split respecting quoted strings (single quotes for values, double quotes for identifiers) AND comments (`-- ...` line comments and `/* ... */` block comments). Empty statements (bare semicolons, trailing semicolons) are silently skipped.

## Scenarios

### Scenario: Statement splitting respects quoted strings

* *GIVEN* the SQL input is `SELECT 'hello; world' AS val`
* *WHEN* the command splits statements
* *THEN* it MUST treat the entire input as a single statement
* *AND* the semicolon inside the string literal MUST NOT split the statement

### Scenario: Trailing semicolons produce no empty statements

* *GIVEN* the SQL input is `SELECT 1; SELECT 2;`
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 2 statements
* *AND* the trailing semicolon MUST NOT produce an empty third statement

### Scenario: Semicolon inside a line comment does not split statements

* *GIVEN* the SQL input is `SELECT 1 -- a; b; c\n`
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 1 statement
* *AND* the line comment MUST be preserved verbatim in the returned statement text

### Scenario: Semicolon inside a block comment does not split statements

* *GIVEN* the SQL input is `SELECT /* a; b */ 1`
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 1 statement
* *AND* the block comment MUST be preserved verbatim in the returned statement text

### Scenario: Statement splitting ignores semicolons inside line comments without rewriting input

* *GIVEN* the SQL input is `SELECT 1 -- a; b; c\nUNION ALL SELECT 2`
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 1 statement
* *AND* the returned statement text MUST include the line comment verbatim

### Scenario: Statement splitting ignores semicolons inside block comments without rewriting input

* *GIVEN* the SQL input is `SELECT /* a; b */ 1; SELECT 2`
* *WHEN* the command splits statements
* *THEN* it MUST produce exactly 2 statements
* *AND* the first returned statement MUST include the block comment verbatim
