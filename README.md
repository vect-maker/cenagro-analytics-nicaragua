# CENAGRO 2011 Analytics Ecosystem (Nicaragua)

> 🌐 **Language:** **English** | [Español](README.es.md)

A reproducible, code-first, single-node data engineering pipeline for ingesting, transforming, modeling, and analyzing microdata from Nicaragua's **IV National Agricultural Census (CENAGRO 2011)**. Built around a local **Medallion Lakehouse** discipline using **Rust** (`ambers` + **Apache DataFusion**), **Apache Parquet**, **DuckDB**, **Podman**, **Just**, and **Typst**.

---

## 🌐 Public BI Deployment (Legacy / Archived)

The static Evidence.dev analytics portal remains publicly accessible for reference:
**[cenagro-analytics-ni.netlify.app](https://cenagro-analytics-ni.netlify.app)** *(deprecated / unmaintained; see [analytics/README.md](analytics/README.md))*.

## 🗄️ Open-Access Research Dataset

The cleaned, downcasted, and denormalized CENAGRO 2011 microdata is publicly available in columnar Parquet format:

* **DOI:** [10.5281/zenodo.20652059](https://zenodo.org/records/20652059)
* **Format:** Apache Parquet (`zstd`-compressed)
* **License:** CC-BY 4.0 (International Attribution)
* **Description:** Silver-layer farm-level dataset (`farms.parquet`) resulting from the Rust ETL pipeline (`cenagro-cli`), joining farm and parcel records with strict typing and derived analytical metrics.

> **Note for researchers:** The dataset is optimized for modern columnar/OLAP engines (DuckDB, Apache Arrow, Apache DataFusion, Polars).

---

## 🚀 Architecture & Capabilities

* **Unified Rust CLI (`cenagro-cli`):** Built with `clap`, `reqwest`, `ambers`, and `Apache DataFusion`, consolidating `.sav` download, lossless Bronze Parquet + JSON metadata ingestion, and vectorized Silver transformation into a single statically compiled binary.
* **Local Medallion Pattern (No External Cloud Services):**
  * **Raw (`data/raw/`):** Unmodified official `.sav` binary files from INIDE.
  * **Bronze (`data/bronze/`):** Lossless `.sav` → Parquet conversion (`ambers`) + extracted semantic dictionaries (`*-metadata.json`).
  * **Silver (`data/silver/`):** Typed, downcasted (`UInt8`/`UInt16`/`Float32`), missing-value normalized, farm–parcel joined wide table with derived metrics (`farms.parquet`).
  * **Gold (`warehouse/` & `paper/data/`):** Star-schema dimensional model, SQL views (`UNPIVOT`), and pre-aggregated CSV exports in **DuckDB** (`warehouse.duckdb`).
* **Code-First & Plain-Text Reproducibility:** Source code, SQL, Typst manuscripts, CeTZ charts, BibTeX, and Containerfiles are plain text, orchestrated deterministically with **Just** and isolated in rootless **Podman** containers.
* **Typesetting as Code (`Typst`):** Monograph, methodological scientific article, JUDC abstract, and slides compiled reproducibly to `docs/*.pdf`.

---

## 📂 Repository Structure

| Directory | Purpose |
| :--- | :--- |
| `etl/` | Unified **Rust** CLI (`cenagro-cli`) for download, `.sav` ingestion (`ambers`), and vectorized transformation (**DataFusion**). |
| `warehouse/` | **DuckDB** analytical warehouse (`warehouse.duckdb`) and SQL scripts (`sql/`) for dimensions, views, and CSV exports. |
| `analytics/` | *(Archived / Legacy)* Static BI portal built with **Evidence.dev**. |
| `paper/` | **Typst** monograph (`monograph/`), scientific article (`article/`), JUDC abstract, and presentation slides (`slides/`). |
| `infra/` | OCI **Containerfile** definitions for Rust compiler/runtime, Typst, and legacy Evidence.dev. |
| `mappings/` | Master CSV dimension dictionaries for geographic and categorical variables. |
| `docs/` | Compiled PDFs, publication diagnostics, writing guides, and English technical notes (`docs/notes/`). |

---

## 💻 System Requirements

Developed and tested on **Fedora Aurora** (Linux). The `justfile` recipes execute **Bash** commands and work across the Linux ecosystem (and can also run on **macOS** or **Windows** via **WSL** with `podman`, `just`, and `bash` installed).

### Required Tools
* **Podman:** Daemonless, rootless OCI container engine for isolated Rust and Typst execution.
* **Just:** Deterministic task runner (`justfile`) orchestrating all pipeline stages.
* **DuckDB:** Embedded OLAP database engine for building and querying `warehouse/warehouse.duckdb`.

### Optional Dev Environment
* **Zellij** & **Neovim (NvChad):** Preconfigured terminal workspace via `just enter`.

---

## 🛠️ Pipeline Workflow

```mermaid
flowchart TD
    C1["⚡ just etl download"] --> F1[("data/raw/*.sav\n(Raw)")]
    F1 --> C2["⚡ just etl ingest"]
    C2 --> F2[("data/bronze/*.parquet\n(Bronze)")]
    F2 --> C3["⚡ just etl transform"]
    C3 --> F3[("data/silver/farms.parquet\n(Silver)")]
    F3 --> C4["⚡ just warehouse build"]
    M1[("mappings/*.csv\n(Dimensions)")] --> C4
    C4 --> F4[("warehouse/warehouse.duckdb\n(Gold)")]
    F4 --> C5["⚡ just warehouse export-paper"]
    C5 --> F5[("paper/data/*.csv")]
    F5 --> C6["⚡ just paper compile"]
    C6 --> PDF["📄 docs/*.pdf\n(Typst)"]
```

| Step | Command | Input | Output |
| :---: | :--- | :--- | :--- |
| **1** | `just etl download` | INIDE source URLs | `data/raw/*.sav` |
| **2** | `just etl ingest` | `data/raw/*.sav` | `data/bronze/*.parquet` + `*-metadata.json` |
| **3** | `just etl transform` | `data/bronze/*.parquet` (farms + parcels) | `data/silver/farms.parquet` |
| **4** | `just warehouse build` | `data/silver/farms.parquet` + `mappings/*.csv` | `warehouse/warehouse.duckdb` |
| **5** | `just warehouse export-paper` | `warehouse/warehouse.duckdb` | `paper/data/*.csv` |
| **6** | `just paper compile` | `paper/` + `paper/data/*.csv` | `docs/*.pdf` |

### Initial Setup

```bash
# Full setup (container images, dependencies, and raw census download)
just setup

# Or per-module setup:
just etl build-compiler           # Rust compiler image (mold + clang)
just etl build                    # cenagro-cli container (debug; use `build-prod` for release)
just paper build-container        # Typst container image
```

### Downstream Querying

Once `warehouse/warehouse.duckdb` is built, it can be queried directly via the **DuckDB CLI**, consumed from **Python** (`duckdb` + `pandas`), or used to compile the **Typst** deliverables:

```bash
just paper compile-article        # Compile scientific article -> docs/article.pdf
just paper compile-monograph      # Compile full monograph -> docs/main.pdf
```

---

## ⚖️ Dual Licensing & Attribution

This repository uses a dual-licensing scheme (see [LICENSE](LICENSE) for full details):

* **Source Code & Data Pipeline (`etl/`, `warehouse/`, `infra/`, `justfile`s):** **[MIT License](LICENSE)** — Copyright (c) 2026 **José Daniel Miranda Pérez**.
* **Integrative Monograph & Slides (`paper/monograph/`, `paper/slides/`):** **[CC-BY 4.0](LICENSE)** — Co-authored by **José Daniel Miranda Pérez, Kendall Ezequiel Aguilar Rodríguez, Ricardo Alberto Oyarzo Morales, and Luis David Medrano Dávila** (UNAN-Managua).
* **Methodological Scientific Article (`paper/article/`):** **[CC-BY 4.0](LICENSE)** — Sole author: **José Daniel Miranda Pérez**.
* **Processed Parquet Dataset (Zenodo):** **[CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/)** — Created by **José Daniel Miranda Pérez** ([10.5281/zenodo.20652059](https://zenodo.org/records/20652059)).
* **Third-Party Official Documents (`docs/references/cited/`):** INIDE, MAGFOR, and GRUN publications preserved for reproducibility under [Fair Use & Disclaimer](docs/references/README.md).

---

## 📖 How to Cite

### 1. Data Engineering Pipeline & Architecture
```bibtex
@software{miranda2026pipeline,
  author  = {Miranda Pérez, José Daniel},
  title   = {CENAGRO Analytics Pipeline: High-Performance Data Engineering and Modern Data Stack for Agricultural Census Microdata},
  year    = {2026},
  url     = {https://github.com/vect-maker/cenagro-analytics-nicaragua},
  version = {1.0.0}
}
```

### 2. Processed Parquet Dataset (Zenodo)
```bibtex
@dataset{miranda2026dataset,
  author    = {Miranda Pérez, José Daniel},
  title     = {Processed Dataset: CENAGRO 2011 (Nicaragua) - Agricultural Financing and Labor Impact},
  year      = {2026},
  publisher = {Zenodo},
  version   = {1.0.0},
  doi       = {10.5281/zenodo.20652059},
  url       = {https://doi.org/10.5281/zenodo.20652059}
}
```

### 3. Integrative Monograph (All Co-Authors)
```bibtex
@article{aguilar2026impacto,
  author  = {Aguilar Rodríguez, Kendall Ezequiel and Miranda Pérez, José Daniel and Oyarzo Morales, Ricardo Alberto and Medrano Dávila, Luis David},
  title   = {Impacto del Financiamiento en la Generación de Empleo y Diversificación Productiva de las Explotaciones Agropecuarias de Nicaragua (CENAGRO 2011)},
  year    = {2026},
  school  = {Universidad Nacional Autónoma de Nicaragua, Managua (UNAN-Managua)},
  note    = {Carrera de Ingeniería en Ciencias de Datos}
}
```
