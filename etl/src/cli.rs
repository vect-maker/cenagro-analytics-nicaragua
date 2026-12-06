use clap::{Args, Parser, Subcommand};

/// CLI for the CENAGRO 2011 data pipeline.
#[derive(Parser, Debug)]
#[command(name = "cenagro-cli", version, about = "CENAGRO 2011 data pipeline CLI")]
pub struct Cli {
    /// Enable verbose debug logging (overridden by RUST_LOG)
    #[arg(short, long, global = true)]
    pub verbose: bool,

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
    #[arg(long, env = "OUT_DIR", default_value = "data/raw")]
    pub out_dir: String,

    /// Re-download files even if they already exist
    #[arg(short, long)]
    pub force: bool,
}

#[derive(Args, Clone, Debug)]
pub struct IngestArgs {
    /// Directory containing raw .sav source files
    #[arg(long, env = "IN_DIR", default_value = "data/raw")]
    pub in_dir: String,

    /// Output directory for Bronze Parquet and JSON metadata files
    #[arg(long, env = "OUT_DIR", default_value = "data/bronze")]
    pub out_dir: String,
}

#[derive(Args, Clone, Debug)]
pub struct TransformArgs {
    /// Path to the Bronze farms Parquet dataset
    #[arg(
        long,
        env = "FARMS_PATH",
        default_value = "data/bronze/cenagro-2011-explotaciones-agropecuarias.parquet"
    )]
    pub farms_path: String,

    /// Path to the Bronze parcels land-use Parquet dataset
    #[arg(
        long,
        env = "PARCELS_PATH",
        default_value = "data/bronze/cenagro-2011-parcelas-aprovechamiento-tierra.parquet"
    )]
    pub parcels_path: String,

    /// Output directory for Silver transformed Parquet datasets
    #[arg(long, env = "OUT_DIR", default_value = "data/silver")]
    pub out_dir: String,
}
