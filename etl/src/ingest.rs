use anyhow::{Context, Result, bail};
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::Path;
use tracing::{info, warn};

const TARGET_FILES: &[(&str, &str)] = &[
    (
        "cenagro-2011-explotaciones-agropecuarias.sav",
        "cenagro-2011-explotaciones-agropecuarias",
    ),
    (
        "cenagro-2011-parcelas-aprovechamiento-tierra.sav",
        "cenagro-2011-parcelas-aprovechamiento-tierra",
    ),
    (
        "cenagro-2011-parcelas-tenencia.sav",
        "cenagro-2011-parcelas-tenencia",
    ),
];

#[derive(Serialize)]
struct SpssMetadataJson {
    variable_value_labels: BTreeMap<String, BTreeMap<String, String>>,
    column_names_to_labels: BTreeMap<String, String>,
}

/// Convert all CENAGRO 2011 .sav files in `in_dir` into Bronze Parquet and JSON metadata in `out_dir`.
pub fn ingest_all(in_dir: &str, out_dir: &str) -> Result<()> {
    let in_path = Path::new(in_dir);
    let out_path = Path::new(out_dir);
    fs::create_dir_all(out_path)
        .with_context(|| format!("Failed to create directory '{out_dir}'"))?;

    let mut converted_any = false;
    for (sav_filename, stem) in TARGET_FILES {
        let sav_path = in_path.join(sav_filename);
        if !sav_path.exists() {
            warn!(path = %sav_path.display(), "Skipping missing .sav file");
            continue;
        }
        convert_to_parquet(&sav_path, stem, out_path)?;
        converted_any = true;
    }

    if !converted_any {
        bail!(
            "No source .sav files found in '{}' to convert. Run 'just etl download' first.",
            in_path.display()
        );
    }

    Ok(())
}

fn convert_to_parquet(sav_path: &Path, stem: &str, out_dir: &Path) -> Result<()> {
    info!(
        src = %sav_path.display(),
        out_dir = %out_dir.display(),
        "Converting .sav to Bronze Parquet and JSON metadata"
    );

    let (batch, meta) = ambers::read_sav(sav_path)
        .with_context(|| format!("Failed to read SPSS file '{}'", sav_path.display()))?;

    let variable_value_labels = meta
        .variable_value_labels
        .iter()
        .map(|(var, labels)| {
            let map = labels
                .iter()
                .map(|(val, lbl)| (val.to_string(), lbl.clone()))
                .collect();
            (var.clone(), map)
        })
        .collect();

    let column_names_to_labels = meta
        .variable_labels
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    let meta_json = SpssMetadataJson {
        variable_value_labels,
        column_names_to_labels,
    };

    let meta_path = out_dir.join(format!("{stem}-metadata.json"));
    let meta_file = File::create(&meta_path)
        .with_context(|| format!("Failed to create '{}'", meta_path.display()))?;
    serde_json::to_writer_pretty(meta_file, &meta_json)
        .with_context(|| format!("Failed to write '{}'", meta_path.display()))?;

    let parquet_path = out_dir.join(format!("{stem}.parquet"));
    let pq_file = File::create(&parquet_path)
        .with_context(|| format!("Failed to create '{}'", parquet_path.display()))?;
    let props = WriterProperties::builder()
        .set_compression(Compression::SNAPPY)
        .build();
    let mut writer = ArrowWriter::try_new(pq_file, batch.schema(), Some(props))
        .context("Failed to initialize Parquet writer")?;
    writer.write(&batch).context("Failed to write Parquet batch")?;
    writer.close().context("Failed to close Parquet writer")?;

    info!(
        path = %parquet_path.display(),
        rows = batch.num_rows(),
        cols = batch.num_columns(),
        "Created Bronze Parquet"
    );
    info!(path = %meta_path.display(), "Created metadata JSON");

    Ok(())
}
