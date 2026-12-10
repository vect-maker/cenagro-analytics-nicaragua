# Local Medallion Lakehouse Pattern (Without External Services)

- **Target article sections:** Materials & Methods *(architecture design)*, Discussion *(pragmatic Lakehouse adoption without cloud/cluster overhead)*.
- **Suggested citations:** `@armbrust2021lakehouse`, `@armbrust2020deltalake`, `@mcsherry2015cost`.

## Core Idea

Although the pipeline follows a **Lakehouse-style Medallion Architecture**, it does **not** rely on any external cloud service, managed lakehouse platform, object-store server, or distributed metastore (e.g., Databricks, Delta Lake clusters, Apache Iceberg catalogs, or S3/MinIO). Instead, we adopt the Medallion concept purely as a **local, deterministic file-processing discipline** on a single node.

## Layer Mapping & Engine Boundaries on Local Filesystem

A key architectural boundary separates **Rust** (responsible for ingestion, cleaning, and row-level metric enrichment up to Silver) from **DuckDB** (responsible for Gold dimensional modeling and analytical aggregations):

1. **Raw (`data/raw/`) — Rust (`cenagro-cli download`):** Original binary `.sav` files downloaded from INIDE, preserved untouched.
2. **Bronze (`data/bronze/`) — Rust (`ambers`):** Lossless binary-to-columnar conversion into Apache Parquet (`*.parquet`) alongside extracted SPSS semantic dictionaries (`*-metadata.json`).
3. **Silver (`data/silver/`) — Rust (`Apache DataFusion`):** Data cleaning, sentinel normalization, deterministic downcasting (`UInt8`, `UInt16`, `Float32`), farm–parcel joining, and **computation of derived farm-level metrics** (e.g., labor intensity, permanent labor ratio, diversification index, pasture-to-crop ratio), materialized as `farms.parquet` (`zstd`-compressed).
4. **Gold (`warehouse/` & `paper/data/`) — DuckDB (`warehouse.duckdb`):** Consumes the already-cleaned, metric-enriched Silver `farms.parquet` to build the star-schema dimensional model, domain-specific analytical views (`UNPIVOT`), and pre-aggregated CSVs for BI (`Evidence.dev`) and Typst publication.

## Why This Distinction Matters for the Paper

- Clarifies to reviewers that "Lakehouse / Medallion" here refers to **logical data-refinement stages and open columnar storage**, not heavy managed platforms or distributed metastores.
- **Cloud-portable without cloud lock-in:** While the pipeline does not require external cloud services to run, packaging it as an OCI container (`Podman`/`Docker`) means the exact same single-node workflow can run on a local workstation **or** be deployed onto any cloud VM or container runtime.
- Demonstrates that small research teams and public statistical offices can gain the auditability and separation of concerns of a Medallion pipeline using plain directories, Parquet, Rust, and DuckDB at minimal infrastructure cost.
