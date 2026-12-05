use anyhow::{Context, Result, bail};
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Cursor;
use std::path::Path;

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

/// Convert all CENAGRO 2011 .sav files in `data_dir` into Parquet and JSON metadata.
pub fn ingest_all(data_dir: &str) -> Result<()> {
    let dir = Path::new(data_dir);
    fs::create_dir_all(dir)
        .with_context(|| format!("Failed to create directory '{data_dir}'"))?;

    let mut converted_any = false;
    for (sav_filename, stem) in TARGET_FILES {
        let sav_path = dir.join(sav_filename);
        if !sav_path.exists() {
            println!("Skipping {}: file does not exist.", sav_path.display());
            continue;
        }
        convert_to_parquet(&sav_path, stem, dir)?;
        converted_any = true;
    }

    if !converted_any {
        bail!(
            "No source .sav files found in '{}' to convert. Run 'just download-data' first.",
            dir.display()
        );
    }

    Ok(())
}

fn convert_to_parquet(sav_path: &Path, stem: &str, out_dir: &Path) -> Result<()> {
    println!(
        "Converting '{}' to Parquet and JSON metadata in '{}'...",
        sav_path.display(),
        out_dir.display()
    );

    let (batch_57, meta) = ambers::read_sav(sav_path)
        .with_context(|| format!("Failed to read SPSS file '{}'", sav_path.display()))?;

    // Bridge ambers (arrow 57) -> parquet (arrow 60) safely via Arrow IPC stream
    let mut ipc_buf = Vec::new();
    {
        let mut ipc_writer =
            arrow_57::ipc::writer::StreamWriter::try_new(&mut ipc_buf, &batch_57.schema())
                .context("Failed to initialize Arrow 57 IPC writer")?;
        ipc_writer
            .write(&batch_57)
            .context("Failed to serialize Arrow 57 batch")?;
        ipc_writer
            .finish()
            .context("Failed to finish Arrow 57 IPC stream")?;
    }
    let mut ipc_reader = arrow_ipc::reader::StreamReader::try_new(Cursor::new(ipc_buf), None)
        .context("Failed to initialize Arrow 60 IPC reader")?;
    let batch = ipc_reader
        .next()
        .context("Empty Arrow IPC stream")?
        .context("Failed to decode Arrow 60 batch")?;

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

    println!(
        "✓ Created {} ({} rows, {} columns)",
        parquet_path.display(),
        batch.num_rows(),
        batch.num_columns()
    );
    println!("✓ Created {}", meta_path.display());

    Ok(())
}
