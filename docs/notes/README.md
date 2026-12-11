# Technical Notes for the Scientific Article

Working notes folder to capture engineering decisions, technical quirks, and methodological rationale that are not covered in the monograph ([paper/monograph/main.typ](../../paper/monograph/main.typ)), but will feed into the IMRyD sections of [paper/article/article.typ](../../paper/article/article.typ).

## Standard

- **Language & Naming:** All note **filenames** (kebab-case) and **contents** in `docs/notes/` must be written in **English** to support clearer idea development.
- **Article Outputs:** Final manuscript deliverables under `paper/article/` are written in **Spanish** for Latin American academic communication.

## Notes Index

| Note | Core Focus | Target Sections |
| :--- | :--- | :--- |
| [code-first-reproducibility.md](code-first-reproducibility.md) | Code-first / plain-text paradigm, `Just` (Bash recipes), rootless `Podman`, and OS portability caveats | Materials & Methods, Discussion |
| [local-medallion-lakehouse.md](local-medallion-lakehouse.md) | Using Medallion Lakehouse as a local file-processing pattern without external cloud/catalog services | Materials & Methods, Discussion |
| [evidence-bi-layer-status.md](evidence-bi-layer-status.md) | Deprecated/unmaintained status of `analytics/` (Evidence.dev) and its role as a low-cost static BI layer | Materials & Methods, Discussion / Future Work |
| [spss-rust-pipeline-quirks.md](spss-rust-pipeline-quirks.md) | `cenagro-cli` (`clap`/`reqwest`/`ambers`/`DataFusion`), composite key join, SPSS *"perdido"* null encoding, hardcoded mappings limitation, and DuckDB CLI/Python interoperability | Materials & Methods, Discussion / Future Work |
| [python-prototype-to-rust-production.md](python-prototype-to-rust-production.md) | Exploratory prototyping in Python vs. porting stable logic to a single containerized Rust binary for deterministic reproducibility | Materials & Methods, Discussion |
| [authorship-and-licensing.md](authorship-and-licensing.md) | Sole authorship of José Daniel Miranda Pérez (pipeline & article), tutor role, and MIT / CC-BY 4.0 dual licensing | Header, CRediT, Data/Code Availability |
