# Plan Review Findings: fix-sql-script-terminator-crlf

## Summary
- Axes checked: 4/4
- Total findings: 3 (Blockers: 0, Findings: 3)
- Intent Fidelity blockers: 0

## Intent Fidelity
No objection, axis checked. Issue #59 asks for "A `/` line ended by `\r\n` ends the script body exactly as a `/` line ended by `\n` does". The interview chose to accept CRLF, with no trailing-space tolerance and `\r\n` kept inside bodies. plan.md § Requirements and the three NEW scenarios do exactly that. They cover the issue's two-scripts-plus-statement reproduction and the final `/\r` case. D1 (a lone `\r` is not a line break) and D2 (the REPL needs no change) stay within the request. I checked D2: `ReplSession::dispatch_line` in `src/commands/interactive.rs` joins editor lines with `\n` before it calls `split_statements`, so the REPL never sees CRLF.

## Feasibility
No objection, axis checked. The change is local to `StatementScanner::scan_script_body` in `src/commands/sql.rs`. `Peekable<Chars>` can look two characters ahead with a clone. Integration tests run against the Docker Exasol that AGENTS.md already requires. No security, performance, or migration impact. LF behavior is unchanged, and the existing LF unit tests guard it.

## Requirement Quality

#### [COMPLETENESS_GAP] FINDINGS
- Location: sql/execution-flow/spec.md § Scenario: CRLF batch with script bodies runs every statement
- Issue: The scenario requires that "both scripts MUST exist in the database and the schema comment MUST be set". The GIVEN states only "a valid connection to Exasol". It never says that the target schema exists. `CREATE SCRIPT` and `COMMENT ON SCHEMA` both fail without it.
- Fix: Add a GIVEN step "*AND* the schema that the scripts and the comment name exists". In the plan.md § Scenario Coverage row, note that the test creates its own uniquely named schema, so it does not collide with other tests in `tests/cli_test.rs`.

#### [COMPLETENESS_GAP] FINDINGS
- Location: plan.md § Requirements, row "Unchanged"; plan.md § Scenario Coverage
- Issue: The row says "`/` followed by spaces or tabs, and a lone `\r` without `\n` mid-input, stay body text". D1 makes this a deliberate boundary. No scenario or test pins it, so a later change could widen the terminator to `/\r<anything>` and nothing would fail.
- Fix: In plan.md § Scenario Coverage, add a unit test such as `split_script_body_slash_cr_mid_input_stays_body`. It asserts that `/\r` followed by a character other than `\n`, mid-input, does not end the body. No new spec scenario is needed. Name it in the Verification section.

## Design Depth

#### [DESIGN_VIOLATION] FINDINGS
- Location: plan.md § Requirements, rows "Body end" and "Line start" (and the "consumed with the `/`" part of "Terminator match")
- Issue: Principle: no code without a behavior it changes. `StatementScanner::flush` already calls `self.current.trim()`. So any trailing `\r\n` before the `/` line is stripped without the "Body end" rule. A `\r\n` left over after the `/` becomes leading whitespace of the next statement and is trimmed too, and a lone final `\r` is a whitespace-only statement that gets skipped. The "Line start" rule (`\r` leaves `line_start` unchanged) has no effect on CRLF input, because `\r` always sits just before the `\n` that sets `line_start = true`. Its only effect is to make a line like `\r/` (or ` \r/`) count as a terminator, which goes against D1's "a lone `\r` … is not a line break". The fix the scenarios need is to widen the peek condition to also accept `\r` followed by `\n` or the end of input.
- Fix: In plan.md § Requirements, drop the "Line start" row. Reduce "Body end" to a note that `flush`'s trim already removes the line ending before the `/` line, and keep the existing `\n` pop or drop it as the implementer prefers. Mark consuming the `\r` as optional. Also correct the § Context bullet "only the line ending before the `/` line is dropped": `flush` trims all leading and trailing whitespace of every statement today, so the ADR `preserve-sql-strip-comments-classification-only` is not the constraint that shapes this rule.

No objection to the remaining Design Depth checks: there are no `ADR: yes` directions and no architecture delta. The change sits inside the existing ScriptBody state, which matches the accepted ADR `auto-detect-script-bodies-scriptbody-state`, so there is no `[ADR_CONFLICT]` or `[ARCHITECTURE_DRIFT]`.
