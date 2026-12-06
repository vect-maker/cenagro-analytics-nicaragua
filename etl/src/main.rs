use anyhow::Result;
use cenagro_cli::cli::{Cli, Commands, TransformArgs};
use cenagro_cli::download;
use cenagro_cli::ingest;
use cenagro_cli::pipelines;
use cenagro_cli::saver;
use clap::Parser;
use datafusion::prelude::*;
use std::time::Instant;
use tracing::{info, info_span};
use tracing_subscriber::EnvFilter;

#[global_allocator]
static ALLOC: snmalloc_rs::SnMalloc = snmalloc_rs::SnMalloc;

fn init_tracing(verbose: bool) {
    let default_level = if verbose {
        "cenagro_cli=debug"
    } else {
        "cenagro_cli=info"
    };
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();
}

async fn run_transform(args: TransformArgs) -> Result<()> {
    let _span = info_span!(
        "transform",
        farms = %args.farms_path,
        parcels = %args.parcels_path,
        out_dir = %args.out_dir
    )
    .entered();

    info!("Starting transformation pipeline");
    let timer = Instant::now();

    std::fs::create_dir_all(&args.out_dir)?;

    let ctx = SessionContext::new();

    let farms =
        pipelines::farms::run_farms_pipeline(&ctx, &args.farms_path, &args.out_dir).await?;
    let parcels =
        pipelines::parcels::run_parcels_pipeline(&ctx, &args.parcels_path, &args.out_dir).await?;

    let farms = pipelines::dataset_join::run_dataset_join_pipeline(&ctx, farms, parcels).await?;
    let farms = pipelines::metrics::run_metrics_pipeline(&ctx, farms).await?;

    let out_file = format!("{}/farms.parquet", &args.out_dir);
    saver::save_data(farms, &out_file).await?;

    info!(output = %out_file, elapsed = ?timer.elapsed(), "Transformation complete");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    match cli.command {
        Commands::Download(args) => download::download_all(&args.out_dir, args.force).await,
        Commands::Ingest(args) => ingest::ingest_all(&args.in_dir, &args.out_dir),
        Commands::Transform(args) => run_transform(args).await,
    }
}
