use anyhow::Result;
use cenagro_cli::cli::{Cli, Commands, TransformArgs};
use cenagro_cli::download;
use cenagro_cli::ingest;
use cenagro_cli::pipelines;
use cenagro_cli::saver;
use clap::Parser;
use datafusion::prelude::*;
use std::time::Instant;

#[global_allocator]
static ALLOC: snmalloc_rs::SnMalloc = snmalloc_rs::SnMalloc;

async fn run_transform(args: TransformArgs) -> Result<()> {
    println!("Starting processing of data");
    let timer = Instant::now();

    std::fs::create_dir_all(&args.out_dir)?;

    let ctx = SessionContext::new();

    let farms =
        pipelines::farms::run_farms_pipeline(&ctx, &args.farms_path, &args.out_dir).await?;
    let parcels =
        pipelines::parcels::run_parcels_pipeline(&ctx, &args.parcels_path, &args.out_dir).await?;

    let farms = pipelines::dataset_join::run_dataset_join_pipeline(&ctx, farms, parcels).await?;
    let farms = pipelines::metrics::run_metrics_pipeline(&ctx, farms).await?;

    saver::save_data(farms, &format!("{}/farms.parquet", &args.out_dir)).await?;

    println!("Finished in {:.2?}", timer.elapsed());
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Download(args) => download::download_all(&args.out_dir, args.force).await,
        Commands::Ingest(args) => ingest::ingest_all(&args.in_dir, &args.out_dir),
        Commands::Transform(args) => run_transform(args).await,
    }
}
