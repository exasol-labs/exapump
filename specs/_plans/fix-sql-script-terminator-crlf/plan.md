# Plan: fix-sql-script-terminator-crlf

## Summary

The SQL statement splitter ends a `CREATE … SCRIPT … AS` body at a lone `/` line with CRLF line endings, as it does with LF. A CRLF batch then runs every statement instead of silently swallowing the rest of the batch into the first script body.

## Context

- Issue: https://github.com/exasol-labs/exapump/issues/59
- `scan_script_body` in `src/commands/sql.rs` accepts `/` as the terminator only when the next character is `\n` or the end of input. On `/\r\n` the next character is `\r`, so the body runs to the end of the input.
- The failure is silent: exapump sends one statement, Exasol accepts it (script bodies are not compiled at `CREATE` time), and the exit code is 0.
- SQL files written in text mode on Windows have CRLF line endings. The splitter behaves the same on every platform.
- The accepted ADR `preserve-sql-strip-comments-classification-only` requires the SQL sent to Exasol to stay unchanged, so lines inside a script body keep their `\r\n`.

## Features

| Feature | Status | Spec |
|---------|--------|------|
| sql/execution-flow | CHANGED | `specs/_plans/fix-sql-script-terminator-crlf/sql/execution-flow/spec.md` |

## Impact

CRLF SQL input with `CREATE … SCRIPT` bodies now runs every statement in the batch. Before, everything after the first script body was sent as part of that body and exapump exited 0. LF input behaves as before. No breaking change.

## Requirements

| Requirement | Details |
|-------------|---------|
| Terminator match | Inside a script body, a `/` at line start followed by `\n`, `\r\n`, a final `\r`, or the end of input ends the body. The `\r` after the `/` is left for the next statement, whose `flush` trims it |
| Body end | `flush` already trims the line ending before the `/` line, so the body does not end in `\r` |
| Unchanged | `/` followed by spaces or tabs, and a lone `\r` without `\n` mid-input, stay body text |

## Dead Code Removal

| Type | Location | Reason |
|------|----------|--------|
| None | | The fix extends the existing terminator check; nothing becomes redundant |

## Verification

### Scenario Coverage

| Scenario | Test Type | Test Location | Test Name |
|----------|-----------|---------------|-----------|
| Lone slash terminator on a CRLF line ends the script body | Unit | `src/commands/sql.rs` | `split_script_body_crlf_terminator_ends_body` |
| Lone slash followed by a final carriage return ends the script body | Unit | `src/commands/sql.rs` | `split_script_body_crlf_terminator_at_end_of_input` |
| (boundary from D1) `/\r` mid-input not followed by `\n` stays body text | Unit | `src/commands/sql.rs` | `split_script_body_slash_cr_mid_input_stays_body` |
| CRLF batch with script bodies runs every statement | Integration | `tests/cli_test.rs` | `sql_crlf_batch_with_script_bodies_runs_every_statement` |

The splitter scenarios are pure computation on a string, so unit tests fit, as for the existing script-body scenarios. The existing LF script-body unit tests stay and guard against regressions.

### Manual Testing

| Feature | Command | Expected Output |
|---------|---------|-----------------|
| sql/execution-flow | `exapump sql 'CREATE SCHEMA IF NOT EXISTS CRLF_TEST' --dsn "$DSN"`, then `printf 'CREATE OR REPLACE PYTHON3 SCALAR SCRIPT CRLF_TEST.FIRST() RETURNS INT AS\r\ndef run(ctx):\r\n    return 1\r\n/\r\nCREATE OR REPLACE PYTHON3 SCALAR SCRIPT CRLF_TEST.SECOND() RETURNS INT AS\r\ndef run(ctx):\r\n    return 2\r\n/\r\nCOMMENT ON SCHEMA CRLF_TEST IS '"'"'after the scripts'"'"';\r\n' \| ./target/debug/exapump sql --dsn "$DSN"` with `DSN='exasol://sys:exasol@localhost:8563?tls=true&validateservercertificate=0'` | stderr shows `[1/3]`, `[2/3]`, `[3/3]` and `3 statements executed, 0 failed`; exit code 0; `SELECT SCRIPT_NAME FROM EXA_ALL_SCRIPTS WHERE SCRIPT_SCHEMA = 'CRLF_TEST'` lists `FIRST` and `SECOND` |

### Checklist

| Step | Command | Expected |
|------|---------|----------|
| Build | `cargo build` | Exit 0 |
| Test | `cargo test` | 0 failures |
| Lint | `cargo clippy --all-targets` | 0 errors/warnings |
| Format | `cargo fmt --check` | No changes |
