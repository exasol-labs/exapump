# Intent: fix-sql-script-terminator-crlf

Source: https://github.com/exasol-labs/exapump/issues/59

## Interview

- Q: A `/` script terminator on a CRLF line (`/\r\n`) is not recognised, so the rest of the batch is swallowed into the first `CREATE SCRIPT` body. How should exapump handle CRLF input?
  A: Accept CRLF: `/\r\n` and a final `/\r` end the script body exactly like `/\n`.
  Rejected: Reject CRLF input with a clear error.
- Q: Should the terminator also allow trailing spaces or tabs after the `/`?
  A: No, CRLF only. `/` followed by spaces stays body text, as today.
  Rejected: Allow trailing spaces and tabs.
- Q: With CRLF input, what happens to the `\r` characters sent to Exasol?
  A: Lines inside the body keep their `\r\n`. Only the line ending before the `/` line is dropped, so the body does not end in `\r`.
  Rejected: Normalise script bodies to LF.

## Directions

- [D1] A lone `\r` line ending (classic Mac) is not a line break for the terminator; only `\r\n` and a final `\r` count, matching the issue's reproduction.
- [D2] The REPL needs no change: the line editor strips line endings before lines reach the splitter.
