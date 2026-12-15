use std::io::Read;

use anyhow::Context;

use exarrow_rs::ImportRowSeparator;

use crate::cli::UploadArgs;
use crate::format::FileFormat;

/// Bounds memory when the file has no line feed near its start.
const DETECT_LIMIT: u64 = 64 * 1024;

/// Executes the upload command: validates input, then either previews schema or imports data.
pub async fn run(args: UploadArgs) -> anyhow::Result<()> {
    let file = &args.files[0];
    let path = std::path::Path::new(file);

    if !path.exists() {
        anyhow::bail!("file not found: {}", path.display());
    }

    let format = crate::format::detect_from_path(path)?;

    match (format, args.dry_run) {
        (FileFormat::Parquet, true) => parquet_dry_run(path, &args.table),
        (FileFormat::Parquet, false) => parquet_import(path, &args).await,
        (FileFormat::Csv, true) => csv_dry_run(path, &args),
        (FileFormat::Csv, false) => csv_import(path, &args).await,
    }
}

fn build_csv_inference_options(args: &UploadArgs) -> exarrow_rs::types::CsvInferenceOptions {
    exarrow_rs::types::CsvInferenceOptions::new()
        .with_delimiter(args.delimiter as u8)
        .with_has_header(!args.no_header)
        .with_quote(Some(args.quote as u8))
        .with_escape(args.escape.map(|c| c as u8))
        .with_null_regex(Some(format!("^{}$", regex::escape(&args.null_value))))
        .with_column_name_mode(exarrow_rs::types::ColumnNameMode::Quoted)
}

/// Exasol keeps the `\r` of a CRLF file in the last column unless IMPORT is told CRLF.
fn detect_row_separator(path: &std::path::Path) -> anyhow::Result<ImportRowSeparator> {
    let mut prefix = Vec::new();
    let context = || {
        format!(
            "failed to read {} to detect its row separator",
            path.display()
        )
    };
    std::fs::File::open(path)
        .with_context(context)?
        .take(DETECT_LIMIT)
        .read_to_end(&mut prefix)
        .with_context(context)?;
    Ok(row_separator_of(&prefix))
}

/// The byte before the first `\n` decides; CSV quoting is ignored.
fn row_separator_of(prefix: &[u8]) -> ImportRowSeparator {
    match prefix.iter().position(|&b| b == b'\n') {
        Some(i) if i > 0 && prefix[i - 1] == b'\r' => ImportRowSeparator::CRLF,
        _ => ImportRowSeparator::LF,
    }
}

fn print_schema(schema: &exarrow_rs::types::InferredTableSchema, table: &str) {
    println!("Columns:");
    for col in &schema.columns {
        println!("  {}: {}", col.ddl_name, col.exasol_type.to_ddl_type());
    }

    let (schema_name, table_name) = super::parse_table_name(table);
    println!();
    println!("{}", schema.to_ddl(table_name, schema_name));
}

fn parquet_dry_run(path: &std::path::Path, table: &str) -> anyhow::Result<()> {
    let schema = exarrow_rs::types::infer_schema_from_parquet(
        path,
        exarrow_rs::types::ColumnNameMode::Quoted,
    )?;

    print_schema(&schema, table);

    Ok(())
}

fn csv_dry_run(path: &std::path::Path, args: &UploadArgs) -> anyhow::Result<()> {
    let options = build_csv_inference_options(args);
    let schema = exarrow_rs::types::infer_schema_from_csv(path, &options)?;
    let row_separator = detect_row_separator(path)?;

    println!("Row separator: {}", row_separator.to_sql());
    print_schema(&schema, &args.table);

    Ok(())
}

async fn parquet_import(path: &std::path::Path, args: &UploadArgs) -> anyhow::Result<()> {
    let schema = exarrow_rs::types::infer_schema_from_parquet(
        path,
        exarrow_rs::types::ColumnNameMode::Quoted,
    )?;

    let mut conn = args.conn.connect().await?;

    let (schema_name, table_name) = super::parse_table_name(&args.table);
    let ddl = schema.to_ddl(table_name, schema_name).replacen(
        "CREATE TABLE",
        "CREATE TABLE IF NOT EXISTS",
        1,
    );
    conn.execute(&ddl).await?;

    let options = exarrow_rs::ParquetImportOptions::new()
        .with_column_name_mode(exarrow_rs::types::ColumnNameMode::Quoted)
        .with_native_parquet(Some(false))
        .use_tls(conn.params().use_tls);

    let rows = conn.import_from_parquet(&args.table, path, options).await?;

    println!("Imported {rows} rows");

    Ok(())
}

async fn csv_import(path: &std::path::Path, args: &UploadArgs) -> anyhow::Result<()> {
    let inference_options = build_csv_inference_options(args);
    let schema = exarrow_rs::types::infer_schema_from_csv(path, &inference_options)?;
    let row_separator = detect_row_separator(path)?;

    let mut conn = args.conn.connect().await?;

    let (schema_name, table_name) = super::parse_table_name(&args.table);
    let ddl = schema.to_ddl(table_name, schema_name).replacen(
        "CREATE TABLE",
        "CREATE TABLE IF NOT EXISTS",
        1,
    );
    conn.execute(&ddl).await?;

    let mut import_options = exarrow_rs::CsvImportOptions::new()
        .column_separator(args.delimiter)
        .column_delimiter(args.quote)
        .row_separator(row_separator)
        .skip_rows(if args.no_header { 0 } else { 1 })
        .use_tls(conn.params().use_tls);

    if !args.null_value.is_empty() {
        import_options = import_options.null_value(&args.null_value);
    }

    let rows = conn
        .import_csv_from_file(&args.table, path, import_options)
        .await?;

    println!("Imported {rows} rows");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: First line ending decides the row separator
    #[test]
    fn detect_row_separator_from_first_line() {
        assert_eq!(
            row_separator_of(b"a,b\r\n1,2\r\n"),
            ImportRowSeparator::CRLF
        );
        assert_eq!(row_separator_of(b"a,b\r\n1,2\n"), ImportRowSeparator::CRLF);
        assert_eq!(row_separator_of(b"a,b\n1,2\r\n"), ImportRowSeparator::LF);
        assert_eq!(row_separator_of(b"a,b\r1,2\r"), ImportRowSeparator::LF);
        assert_eq!(row_separator_of(b"a,b"), ImportRowSeparator::LF);
        assert_eq!(row_separator_of(b"\n"), ImportRowSeparator::LF);
        assert_eq!(row_separator_of(b""), ImportRowSeparator::LF);
    }

    #[test]
    fn detect_row_separator_reads_only_the_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("long.csv");
        let mut bytes = vec![b'x'; DETECT_LIMIT as usize];
        bytes.extend_from_slice(b"\r\n");
        std::fs::write(&path, &bytes).unwrap();
        assert_eq!(detect_row_separator(&path).unwrap(), ImportRowSeparator::LF);
    }
}
