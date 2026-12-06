use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use std::path::Path;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;
use tracing::info;

const SOURCES: &[(&str, &str)] = &[
    (
        "https://www.inide.gob.ni/docs/dataBases/BaseIVCenagro/Cenagro%202011%2001%20Explotaciones%20Agropecuarias.sav",
        "cenagro-2011-explotaciones-agropecuarias.sav",
    ),
    (
        "https://www.inide.gob.ni/docs/dataBases/BaseIVCenagro/Cenagro%202011%2029%20Parcelas-Tenencia.sav",
        "cenagro-2011-parcelas-tenencia.sav",
    ),
    (
        "https://www.inide.gob.ni/docs/dataBases/BaseIVCenagro/Cenagro%202011%2034%20Parcelas-Aprovechamiento%20de%20la%20tierra.sav",
        "cenagro-2011-parcelas-aprovechamiento-tierra.sav",
    ),
];

/// Download all CENAGRO 2011 SPSS (.sav) source files into `out_dir`.
pub async fn download_all(out_dir: &str, force: bool) -> Result<()> {
    let out_path = Path::new(out_dir);
    fs::create_dir_all(out_path)
        .await
        .with_context(|| format!("Failed to create output directory '{out_dir}'"))?;

    let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .context("Failed to build HTTP client")?;

    for (url, filename) in SOURCES {
        let dest = out_path.join(filename);
        if dest.exists() && !force {
            info!(file = %filename, "Skipping download; file already exists");
            continue;
        }

        info!(file = %filename, "Downloading source file");
        download_file(&client, url, &dest, filename).await?;
    }

    Ok(())
}

async fn download_file(client: &Client, url: &str, dest: &Path, label: &str) -> Result<()> {
    let mut res = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("Failed to request {url}"))?
        .error_for_status()
        .with_context(|| format!("HTTP error downloading {url}"))?;

    let total = res.content_length().unwrap_or(0);
    let bar = if total > 0 {
        let pb = ProgressBar::new(total);
        pb.set_style(
            ProgressStyle::with_template(
                "{msg} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})",
            )?
            .progress_chars("#>-"),
        );
        pb
    } else {
        ProgressBar::new_spinner()
    };
    bar.set_message(label.to_string());

    let tmp_path = dest.with_extension("sav.tmp");
    let mut file = File::create(&tmp_path)
        .await
        .with_context(|| format!("Failed to create temp file {}", tmp_path.display()))?;

    while let Some(chunk) = res.chunk().await.context("Failed reading response chunk")? {
        file.write_all(&chunk).await?;
        bar.inc(chunk.len() as u64);
    }

    file.flush().await?;
    drop(file);
    fs::rename(&tmp_path, dest)
        .await
        .with_context(|| format!("Failed to move {} to {}", tmp_path.display(), dest.display()))?;

    bar.finish();
    Ok(())
}
