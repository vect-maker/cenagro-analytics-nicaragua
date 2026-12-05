use clap::{Args, Parser, Subcommand};

/// CLI for the CENAGRO 2011 data pipeline.
#[derive(Parser, Debug)]
#[command(name = "cenagro-cli", version, about = "CENAGRO 2011 data pipeline CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Download CENAGRO 2011 raw SPSS (.sav) source files from INIDE
    Download(DownloadArgs),
    /// Convert CENAGRO 2011 .sav files into Parquet and JSON metadata
    Ingest(IngestArgs),
    /// Transform CENAGRO Parquet datasets into the analytical farms.parquet output
    Transform(TransformArgs),
}

#[derive(Args, Clone, Debug)]
pub struct DownloadArgs {
    /// Output directory for downloaded .sav files
    #[arg(long, env = "OUT_DIR", default_value = "data")]
    pub out_dir: String,

    /// Re-download files even if they already exist
    #[arg(short, long)]
    pub force: bool,
}

#[derive(Args, Clone, Debug)]
pub struct IngestArgs {
    /// Directory containing .sav files and receiving .parquet + metadata outputs
    #[arg(long, env = "OUT_DIR", default_value = "data")]
    pub data_dir: String,
}

#[derive(Args, Clone, Debug)]
pub struct TransformArgs {
    /// Path to the farms Parquet dataset
    #[arg(long, env = "FARMS_PATH")]
    pub farms_path: String,

    /// Path to the parcels land-use Parquet dataset
    #[arg(long, env = "PARCELS_PATH")]
    pub parcels_path: String,

    /// Output directory for transformed Parquet datasets
    #[arg(long, env = "OUT_DIR", default_value = "data")]
    pub out_dir: String,
}
