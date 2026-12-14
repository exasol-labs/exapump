# Code Review Findings: fix-sql-script-terminator-crlf

## Summary
- Files reviewed: 2
- Total findings: 1

## Findings

### src/commands/sql.rs

#### [PLAN_DEVIATION] Requirements table describes a `\r` handling the code does not implement
- Location: `scan_script_body` and `at_line_end`, lines 205-233
- Issue: Two rows of the plan's Requirements table do not match the code. "Terminator match" says "The `\r` is consumed with the `/`", but `at_line_end` only peeks on a cloned iterator. The `\r` after `/` goes through `scan_normal` into the next statement, and that statement's `flush` trims it. "Line start" says "`\r` leaves `line_start` unchanged, like space and tab", but `scan_script_body` still sets `line_start = false` on `\r`, and `scan_normal` sets it to false when `\r` follows `AS`. Neither gap changes behavior for CRLF input, because the `\n` after every `\r` sets `line_start` back to true and `flush` trims the stray `\r`. The three scenario tests and `split_script_body_slash_cr_mid_input_stays_body` pass (`cargo test --bin exapump split_script_body`: 10 passed, 0 failed). The plan should describe the simpler code that ships, not a design that was never built.
- Fix: In `specs/_plans/fix-sql-script-terminator-crlf/plan.md`, under `## Requirements`, replace the "Terminator match" Details text with "Inside a script body, a `/` at line start followed by `\n`, `\r\n`, a final `\r`, or the end of input ends the body. The `\r` after the `/` is left for the next statement, whose `flush` trims it". Then delete the "Line start" row.
