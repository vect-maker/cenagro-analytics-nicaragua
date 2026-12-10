# SPSS-to-DuckDB Rust Pipeline: Implementation & Quirks

- **Target article sections:** Materials & Methods *(pipeline stages, composite key join, SPSS null handling)*, Discussion / Limitations & Future Work *(hardcoded mappings vs. dynamic JSON loading, legacy `.sav` encoding vs. modern columnar engines, downstream DuckDB interoperability)*.

## End-to-End Flow (`cenagro-cli`)

1. **Unified Containerized CLI (`clap`):**
   - All extraction, ingestion, and transformation subcommands (`download`, `ingest`, `transform`) live inside a single Rust CLI binary built with `clap` and distributed inside an OCI container.
2. **Official Fetch (`reqwest`):**
   - The `download` stage fetches the official CENAGRO `.sav` files directly from INIDE via the `reqwest` crate and stores them unmodified in `data/raw/`.
3. **Bronze Ingestion (`ambers` → Parquet + JSON):**
   - The `ingest` stage performs a minimal-change format conversion from `.sav` to Apache Parquet (`data/bronze/`) so the data can be operated on directly in columnar form, while exporting variable and value labels to `*-metadata.json`.
   - Those extracted JSON metadata files were used as the reference to construct the semantic label mappings.
4. **Transformation, Joining & Storage/Compute Optimization (`Apache DataFusion`):**
   - Farms and parcel datasets are joined using a **composite key** (`etl/src/mappings/composite_key.rs`, `etl/src/pipelines/dataset_join.rs`).
   - Storage and compute are optimized via minimal viable integer/float downcasting and `zstd` Parquet compression, producing `data/silver/farms.parquet`.
5. **Gold Layer & Downstream Access (`DuckDB`):**
   - `data/silver/farms.parquet` is loaded into `warehouse/warehouse.duckdb`.
   - Once built, `warehouse.duckdb` serves as a portable, self-contained analytical file: analysts can query it directly via SQL using the **DuckDB CLI**, integrate it with **Python** (via the `duckdb` Python library + `pandas`), or feed static/BI outputs (Evidence.dev, Typst CSVs).

## Key Engineering Quirks & Honest Limitations

### 1. SPSS *"Perdido"* (Missing Value) Encoding
- In legacy `.sav` files, there is no universal, standardized `NULL` representation comparable to modern columnar formats (Arrow/Parquet validity bitmaps). Instead, missing values (*"perdido"*) are encoded as arbitrary numeric sentinel codes chosen by the survey designer (values outside valid label ranges).
- Detecting and normalizing these sentinel codes during transformation is time-consuming and requires careful metadata inspection.
- **Historical context:** Numeric sentinel encoding was a pragmatic space/compute optimization for slow, resource-constrained hardware in the past. Today, modern single-node columnar engines allow proper typed `NULL` handling and high-dimensional processing without needing a compute cluster.

### 2. Hardcoded & Manual Mappings (Future Improvement)
- Currently, label mappings are split between **hardcoded Rust mappings** (`etl/src/mappings/*.rs`) and **manually crafted CSV files** (`mappings/*.csv` loaded into DuckDB).
- **Acknowledged limitation:** Hardcoding mappings couples the pipeline to a specific survey schema. A cleaner future enhancement is **dynamically loading label mappings directly from the extracted `*-metadata.json` files** generated during Bronze ingestion.
