mod fixtures;

use predicates::prelude::*;

#[test]
fn display_top_level_help() {
    fixtures::exapump()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "The simplest path from file to Exasol table",
        ))
        .stdout(predicate::str::contains("upload"))
        .stdout(predicate::str::contains("sql"))
        .stdout(predicate::str::contains("export"))
        .stdout(predicate::str::contains("interactive"))
        .stdout(predicate::str::contains("profile"))
        .stdout(predicate::str::contains("bucketfs"))
        .stdout(predicate::str::contains("--help"))
        .stdout(predicate::str::contains("--version"))
        .stdout(predicate::str::contains("wait"));
}

#[test]
fn display_version() {
    fixtures::exapump()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("exapump"))
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn no_arguments_shows_help() {
    fixtures::exapump()
        .assert()
        .code(2)
        .stdout(predicate::str::contains("upload"))
        .stdout(predicate::str::contains("sql"))
        .stdout(predicate::str::contains("export"))
        .stdout(predicate::str::contains("interactive"))
        .stdout(predicate::str::contains("bucketfs"))
        .stdout(predicate::str::contains("wait"));
}

#[test]
fn upload_help_shows_all_arguments() {
    fixtures::exapump()
        .args(["upload", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<FILES>"))
        .stdout(predicate::str::contains("--table"))
        .stdout(predicate::str::contains("--dsn"))
        .stdout(predicate::str::contains("--profile"))
        .stdout(predicate::str::contains("--dry-run"))
        .stdout(predicate::str::contains("--delimiter"))
        .stdout(predicate::str::contains("--no-header"))
        .stdout(predicate::str::contains("--quote"))
        .stdout(predicate::str::contains("--escape"))
        .stdout(predicate::str::contains("--null-value"));
}

#[test]
fn csv_flags_shown_with_defaults_in_help() {
    fixtures::exapump()
        .args(["upload", "--help"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("--delimiter").and(predicate::str::contains("[default: ,]")),
        )
        .stdout(predicate::str::contains("--quote").and(predicate::str::contains("[default: \"]")))
        .stdout(
            predicate::str::contains("--null-value")
                .and(predicate::str::contains("[default: \"\"]")),
        );
}

#[test]
fn missing_required_arguments() {
    fixtures::exapump()
        .arg("upload")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn dsn_from_environment_variable() {
    let dir = tempfile::tempdir().unwrap();
    let parquet_path = fixtures::create_test_parquet(dir.path());

    fixtures::exapump()
        .env("EXAPUMP_DSN", "exasol://env:pwd@host:8563")
        .args([
            "upload",
            parquet_path.to_str().unwrap(),
            "--table",
            "my_schema.my_table",
            "--dry-run",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("CREATE TABLE"));
}

#[test]
fn dsn_flag_overrides_environment_variable() {
    let dir = tempfile::tempdir().unwrap();
    let parquet_path = fixtures::create_test_parquet(dir.path());

    fixtures::exapump()
        .env("EXAPUMP_DSN", "exasol://env:pwd@host:8563")
        .args([
            "upload",
            parquet_path.to_str().unwrap(),
            "--table",
            "my_schema.my_table",
            "--dsn",
            "exasol://flag:pwd@host:8563",
            "--dry-run",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("CREATE TABLE"));
}

// --- SQL subcommand tests ---

#[test]
fn sql_help_shows_all_arguments() {
    fixtures::exapump()
        .args(["sql", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("[SQL]"))
        .stdout(predicate::str::contains("--dsn"))
        .stdout(predicate::str::contains("--profile"))
        .stdout(predicate::str::contains("--format"))
        .stdout(predicate::str::contains("csv"))
        .stdout(predicate::str::contains("json"));
}

#[test]
fn sql_missing_dsn() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("nonexistent_config.toml");

    fixtures::exapump()
        .env("EXAPUMP_CONFIG", config_path.to_str().unwrap())
        .env_remove("EXAPUMP_DSN")
        .args(["sql", "SELECT 1"])
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("No profiles found in config")
                .or(predicate::str::contains("--dsn"))
                .or(predicate::str::contains("No connection")),
        );
}

#[test]
fn sql_dsn_from_environment_variable() {
    // This will fail to connect but should get past argument parsing
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args(["sql", "SELECT 1"])
        .assert()
        .failure() // fails at connection, not at argument parsing
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn sql_empty_stdin_produces_error() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .arg("sql")
        .assert()
        .failure()
        .stderr(predicate::str::contains("No SQL statements to execute"));
}

#[test]
fn sql_stdin_pipe() {
    // Pipe SQL via stdin — will fail at connection, not at argument parsing
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .arg("sql")
        .write_stdin("SELECT 1")
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn sql_stdin_dash() {
    // Use "-" to explicitly read from stdin
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args(["sql", "-"])
        .write_stdin("SELECT 1")
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn sql_preserves_leading_line_comment_in_executed_sql() {
    // The comment-aware scanner finds the SELECT 1 statement despite the leading
    // line comment. The run must NOT fail with "No SQL statements to execute" —
    // it must proceed to the connection stage and fail there (dummy DSN).
    // This proves the comment was preserved (not stripped away causing the scanner
    // to see an empty input) and the real statement reached the executor path.
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .arg("sql")
        .write_stdin("-- this is a comment\nSELECT 1")
        .assert()
        .failure()
        .stderr(predicate::str::contains("No SQL statements to execute").not())
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn sql_preserves_multiline_block_comment_in_executed_sql() {
    // The comment-aware scanner finds the SELECT 1 statement despite the leading
    // block comment. The run must NOT fail with "No SQL statements to execute" —
    // it must proceed to the connection stage and fail there (dummy DSN).
    // This proves the comment did not cause the scanner to return an empty
    // statement list and the real statement reached the executor path.
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .arg("sql")
        .write_stdin("/* block comment */ SELECT 1")
        .assert()
        .failure()
        .stderr(predicate::str::contains("No SQL statements to execute").not())
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn sql_comment_only_input_yields_no_statements() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .arg("sql")
        .write_stdin("-- just a comment\n/* another */\n")
        .assert()
        .failure()
        .stderr(predicate::str::contains("No SQL statements to execute"));
}

#[test]
fn sql_default_format_is_csv() {
    // sql --help should show csv as default
    fixtures::exapump()
        .args(["sql", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("[default: csv]"));
}

#[test]
fn sql_block_comment_hint_classified_as_query_and_preserved() {
    fixtures::require_exasol!();
    fixtures::install_crypto_provider();

    fixtures::exapump()
        .args([
            "sql",
            "/*snapshot execution*/ SELECT 1",
            "--dsn",
            fixtures::DOCKER_DSN,
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("/*snapshot execution*/"))
        .stderr(predicate::str::contains("1 rows"))
        .stdout(predicate::str::contains("1"));
}

/// Scenario: CRLF batch with script bodies runs every statement
#[tokio::test]
async fn sql_crlf_batch_with_script_bodies_runs_every_statement() {
    fixtures::require_exasol!();
    let (mut conn, schema_name) = fixtures::setup_exasol_schema("crlf_scripts").await;
    let s = schema_name.to_uppercase();

    fixtures::exapump()
        .args(["sql", "--dsn", fixtures::DOCKER_DSN])
        .write_stdin(format!(
            "CREATE OR REPLACE PYTHON3 SCALAR SCRIPT {s}.FIRST() RETURNS INT AS\r\ndef run(ctx):\r\n    return 1\r\n/\r\nCREATE OR REPLACE PYTHON3 SCALAR SCRIPT {s}.SECOND() RETURNS INT AS\r\ndef run(ctx):\r\n    return 2\r\n/\r\nCOMMENT ON SCHEMA {s} IS 'after the scripts';\r\n"
        ))
        .assert()
        .success()
        .stderr(predicate::str::contains("[1/3]"))
        .stderr(predicate::str::contains("[2/3]"))
        .stderr(predicate::str::contains("[3/3]"));

    fixtures::exapump()
        .args([
            "sql",
            &format!(
                "SELECT SCRIPT_NAME FROM EXA_ALL_SCRIPTS WHERE SCRIPT_SCHEMA = '{s}' ORDER BY 1; \
                 SELECT SCHEMA_COMMENT FROM EXA_ALL_SCHEMAS WHERE SCHEMA_NAME = '{s}'"
            ),
            "--dsn",
            fixtures::DOCKER_DSN,
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("FIRST"))
        .stdout(predicate::str::contains("SECOND"))
        .stdout(predicate::str::contains("after the scripts"));

    conn.execute_update(&format!("DROP SCHEMA IF EXISTS {s} CASCADE"))
        .await
        .unwrap();
}

#[tokio::test]
async fn sql_execute_script_with_returns_table_displays_rows() {
    fixtures::require_exasol!();
    let (mut conn, schema_name) = fixtures::setup_exasol_schema("execute_script_rows").await;

    let schema_upper = schema_name.to_uppercase();
    conn.execute_update(&format!(
        "CREATE OR REPLACE SCRIPT {schema_upper}.\"HELLO\"() RETURNS TABLE AS\n  local res = query([[SELECT 42 AS val]])\n  return(res)\n"
    ))
    .await
    .unwrap();

    fixtures::exapump()
        .args([
            "sql",
            &format!(r#"EXECUTE SCRIPT {schema_upper}."HELLO"()"#),
            "--dsn",
            fixtures::DOCKER_DSN,
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("1 rows"))
        .stdout(predicate::str::contains("42"));

    conn.execute_update(&format!("DROP SCHEMA IF EXISTS {schema_upper} CASCADE"))
        .await
        .unwrap();
}

#[tokio::test]
async fn sql_execute_script_without_returns_table_displays_ok() {
    fixtures::require_exasol!();
    let (mut conn, schema_name) = fixtures::setup_exasol_schema("execute_script_noop").await;
    let schema_upper = schema_name.to_uppercase();

    conn.execute_update(&format!(
        r#"CREATE OR REPLACE SCRIPT {schema_upper}."NOOP"() AS
  -- no-op
"#
    ))
    .await
    .unwrap();

    fixtures::exapump()
        .args([
            "sql",
            &format!(r#"EXECUTE SCRIPT {schema_upper}."NOOP"()"#),
            "--dsn",
            fixtures::DOCKER_DSN,
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("OK"))
        .stdout(predicate::str::is_empty());

    conn.execute_update(&format!("DROP SCHEMA IF EXISTS {schema_upper} CASCADE"))
        .await
        .unwrap();
}

// --- Export subcommand tests ---

#[test]
fn export_help_shows_all_arguments() {
    fixtures::exapump()
        .args(["export", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--table"))
        .stdout(predicate::str::contains("--query"))
        .stdout(predicate::str::contains("--output"))
        .stdout(predicate::str::contains("--format"))
        .stdout(predicate::str::contains("--dsn"))
        .stdout(predicate::str::contains("--profile"))
        .stdout(predicate::str::contains("--delimiter"))
        .stdout(predicate::str::contains("--quote"))
        .stdout(predicate::str::contains("--no-header"))
        .stdout(predicate::str::contains("--null-value"))
        .stdout(predicate::str::contains("--timeout"))
        .stdout(predicate::str::contains("--compression"))
        .stdout(predicate::str::contains("--max-rows-per-file"))
        .stdout(predicate::str::contains("--max-file-size"));
}

#[test]
fn export_missing_required_arguments() {
    fixtures::exapump()
        .arg("export")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn export_table_and_query_mutually_exclusive() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--query",
            "SELECT 1",
            "--output",
            "/tmp/test.csv",
            "--format",
            "csv",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot be used with"));
}

#[test]
fn export_either_table_or_query_required() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args(["export", "--output", "/tmp/test.csv", "--format", "csv"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn export_format_is_required() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.csv",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn export_dsn_from_environment_variable() {
    // Will fail at connection, not at argument parsing
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.csv",
            "--format",
            "csv",
        ])
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn export_dsn_flag_overrides_environment_variable() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", "exasol://env:pwd@host:8563")
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.csv",
            "--format",
            "csv",
            "--dsn",
            "exasol://flag:pwd@host:8563",
        ])
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn export_format_accepts_parquet() {
    // --format parquet is accepted (will fail at connection, not arg parsing)
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.parquet",
            "--format",
            "parquet",
        ])
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("connect")
                .or(predicate::str::contains("error"))
                .or(predicate::str::contains("Error")),
        );
}

#[test]
fn export_compression_rejected_for_csv() {
    // --compression with --format csv should fail with a descriptive error
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.csv",
            "--format",
            "csv",
            "--compression",
            "snappy",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("compression").and(predicate::str::contains("Parquet")));
}

#[test]
fn export_timeout_help_documents_seconds_and_csv_only() {
    fixtures::exapump()
        .args(["export", "--help"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Client-side export deadline in seconds (CSV format only)")
                .and(predicate::str::contains(
                    "the deadline bounds only the download phase",
                )),
        );
}

#[test]
fn export_timeout_zero_rejected() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.csv",
            "--format",
            "csv",
            "--timeout",
            "0",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--timeout"));
}

#[test]
fn export_timeout_above_max_rejected() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.csv",
            "--format",
            "csv",
            "--timeout",
            "18446744073709552",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--timeout"));
}

#[test]
fn export_timeout_rejected_for_parquet() {
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.parquet",
            "--format",
            "parquet",
            "--timeout",
            "60",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--timeout").and(predicate::str::contains("CSV")));
}

#[test]
fn export_invalid_compression_rejected() {
    // An invalid compression value should be rejected by clap with valid values listed
    fixtures::exapump()
        .env("EXAPUMP_DSN", fixtures::DUMMY_DSN)
        .args([
            "export",
            "--table",
            "schema.table",
            "--output",
            "/tmp/test.parquet",
            "--format",
            "parquet",
            "--compression",
            "brotli",
        ])
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("invalid value")
                .or(predicate::str::contains("possible values")),
        );
}

// --- Interactive subcommand tests ---

#[test]
fn interactive_help_shows_all_arguments() {
    fixtures::exapump()
        .args(["interactive", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--dsn"))
        .stdout(predicate::str::contains("--profile"))
        .stdout(
            predicate::str::contains("interactive SQL session")
                .or(predicate::str::contains("Interactive")),
        );
}

#[test]
fn interactive_missing_dsn() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("nonexistent_config.toml");

    fixtures::exapump()
        .env("EXAPUMP_CONFIG", config_path.to_str().unwrap())
        .env_remove("EXAPUMP_DSN")
        .args(["interactive"])
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("No profiles found in config")
                .or(predicate::str::contains("--dsn"))
                .or(predicate::str::contains("No connection")),
        );
}

// --- Profile subcommand tests ---

#[test]
fn profile_help_shows_subcommands() {
    fixtures::exapump()
        .args(["profile", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("show"))
        .stdout(predicate::str::contains("add"))
        .stdout(predicate::str::contains("remove"));
}

// --- BucketFS subcommand tests ---

#[test]
fn bucketfs_help_shows_subcommands_and_flags() {
    fixtures::exapump()
        .args(["bucketfs", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ls"))
        .stdout(predicate::str::contains("cp"))
        .stdout(predicate::str::contains("rm"));

    // Connection flags are on each subcommand
    fixtures::exapump()
        .args(["bucketfs", "ls", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--profile"))
        .stdout(predicate::str::contains("--bfs-host"))
        .stdout(predicate::str::contains("--bfs-port"))
        .stdout(predicate::str::contains("--bfs-bucket"))
        .stdout(predicate::str::contains("--bfs-write-password"))
        .stdout(predicate::str::contains("--bfs-read-password"));
}

#[test]
fn bucketfs_ls_help_shows_path_and_recursive() {
    fixtures::exapump()
        .args(["bucketfs", "ls", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("[PATH]"))
        .stdout(predicate::str::contains("--recursive"));
}

#[test]
fn bucketfs_cp_help_shows_source_and_destination() {
    fixtures::exapump()
        .args(["bucketfs", "cp", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<SOURCE>"))
        .stdout(predicate::str::contains("<DESTINATION>"));
}

#[test]
fn bucketfs_rm_help_shows_path() {
    fixtures::exapump()
        .args(["bucketfs", "rm", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<PATH>"));
}

#[test]
fn bucketfs_without_host_or_profile_names_both_remedies() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("no-such-config.toml");

    fixtures::exapump()
        .env("EXAPUMP_CONFIG", config_path.to_str().unwrap())
        .args(["bucketfs", "ls"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--bfs-host"))
        .stderr(predicate::str::contains("exapump profile add"))
        .stderr(predicate::str::contains("No profiles found in config"));
}

#[test]
fn bucketfs_host_override_without_config_skips_profile_error() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("no-such-config.toml");

    fixtures::exapump()
        .env("EXAPUMP_CONFIG", config_path.to_str().unwrap())
        .args([
            "bucketfs",
            "ls",
            "--bfs-host",
            "127.0.0.1",
            "--bfs-port",
            "1",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("No profiles found in config").not())
        .stderr(
            predicate::str::contains("not reachable")
                .or(predicate::str::contains("error sending request")),
        );
}

#[test]
fn bucketfs_host_override_reports_ambiguous_default_profile() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    std::fs::write(
        &config_path,
        r#"
[alpha]
host = "alpha.example.com"
user = "u"
password = "p"
default = true

[beta]
host = "beta.example.com"
user = "u"
password = "p"
default = true
"#,
    )
    .unwrap();

    fixtures::exapump()
        .env("EXAPUMP_CONFIG", config_path.to_str().unwrap())
        .args(["bucketfs", "ls", "--bfs-host", "127.0.0.1"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Multiple default profiles found"))
        .stderr(predicate::str::contains("alpha"))
        .stderr(predicate::str::contains("beta"));
}

#[test]
fn bucketfs_host_override_reports_missing_default_profile() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    std::fs::write(
        &config_path,
        r#"
[alpha]
host = "alpha.example.com"
user = "u"
password = "p"

[beta]
host = "beta.example.com"
user = "u"
password = "p"
"#,
    )
    .unwrap();

    fixtures::exapump()
        .env("EXAPUMP_CONFIG", config_path.to_str().unwrap())
        .args(["bucketfs", "ls", "--bfs-host", "127.0.0.1"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("No default profile set"))
        .stderr(predicate::str::contains("default = true"));
}

#[test]
fn certificate_fingerprint_flag_in_help_for_all_commands() {
    for cmd in ["upload", "export", "sql", "interactive"] {
        fixtures::exapump()
            .args([cmd, "--help"])
            .assert()
            .success()
            .stdout(predicate::str::contains("--certificate-fingerprint"))
            .stdout(predicate::str::contains("SHA-256"));
    }
}

#[test]
fn profile_add_help_includes_certificate_fingerprint() {
    fixtures::exapump()
        .args(["profile", "add", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--certificate-fingerprint"));
}

#[test]
fn transport_flag_in_help_for_all_commands() {
    for cmd in ["upload", "sql", "export", "interactive"] {
        fixtures::exapump()
            .args([cmd, "--help"])
            .assert()
            .success()
            .stdout(predicate::str::contains("--transport"))
            .stdout(predicate::str::contains("native"))
            .stdout(predicate::str::contains("websocket"));
    }
}

#[test]
fn invalid_transport_value_is_rejected() {
    fixtures::exapump()
        .args([
            "sql",
            "--transport",
            "http",
            "--dsn",
            "exasol://x:y@host:8563",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("native").and(predicate::str::contains("websocket")))
        .stderr(
            predicate::str::contains("invalid value")
                .or(predicate::str::contains("possible values")),
        );
}

#[test]
fn profile_add_help_includes_bucketfs_flags() {
    fixtures::exapump()
        .args(["profile", "add", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--bfs-host"))
        .stdout(predicate::str::contains("--bfs-port"))
        .stdout(predicate::str::contains("--bfs-bucket"))
        .stdout(predicate::str::contains("--bfs-write-password"))
        .stdout(predicate::str::contains("--bfs-read-password"))
        .stdout(predicate::str::contains("--bfs-tls"))
        .stdout(predicate::str::contains("--bfs-validate-certificate"));
}

#[tokio::test]
async fn repl_execute_script_with_returns_table_displays_rows() {
    fixtures::require_exasol!();
    let (mut conn, schema_name) = fixtures::setup_exasol_schema("repl_exec_rows").await;
    let schema_upper = schema_name.to_uppercase();

    conn.execute_update(&format!(
        "CREATE OR REPLACE SCRIPT {schema_upper}.\"HELLO\"() RETURNS TABLE AS\n  local res = query([[SELECT 42 AS val]])\n  return(res)\n"
    ))
    .await
    .unwrap();

    fixtures::exapump()
        .args(["interactive", "--dsn", fixtures::DOCKER_DSN])
        .write_stdin(format!("EXECUTE SCRIPT {schema_upper}.\"HELLO\"();\n"))
        .assert()
        .success()
        .stdout(predicate::str::contains("42"));

    conn.execute_update(&format!("DROP SCHEMA IF EXISTS {schema_upper} CASCADE"))
        .await
        .unwrap();
}

#[tokio::test]
async fn repl_execute_script_without_returns_table_displays_ok() {
    fixtures::require_exasol!();
    let (mut conn, schema_name) = fixtures::setup_exasol_schema("repl_exec_noop").await;
    let schema_upper = schema_name.to_uppercase();

    conn.execute_update(&format!(
        "CREATE OR REPLACE SCRIPT {schema_upper}.\"NOOP\"() AS\n  -- no-op\n"
    ))
    .await
    .unwrap();

    fixtures::exapump()
        .args(["interactive", "--dsn", fixtures::DOCKER_DSN])
        .write_stdin(format!("EXECUTE SCRIPT {schema_upper}.\"NOOP\"();\n"))
        .assert()
        .success()
        .stdout(predicate::str::contains("OK"));

    conn.execute_update(&format!("DROP SCHEMA IF EXISTS {schema_upper} CASCADE"))
        .await
        .unwrap();
}
