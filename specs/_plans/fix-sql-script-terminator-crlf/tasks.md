# Tasks: fix-sql-script-terminator-crlf

- [x] Unit test and fix: lone slash terminator on a CRLF line ends the script body (`split_script_body_crlf_terminator_ends_body`)
- [x] Unit test: lone slash followed by a final carriage return ends the script body (`split_script_body_crlf_terminator_at_end_of_input`)
- [x] Unit test: `/\r` mid-input not followed by `\n` stays body text (`split_script_body_slash_cr_mid_input_stays_body`, review finding)
- [x] Integration test: CRLF batch with script bodies runs every statement (`sql_crlf_batch_with_script_bodies_runs_every_statement`)
- [x] Verification: build, test, clippy, fmt, manual run
