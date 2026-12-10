# Code-First Reproducibility & Plain-Text Artifacts

- **Target article sections:** Materials & Methods *(primary)*, Discussion *(contrast against GUI workflows)*.
- **Suggested citations:** `@peng2011reproducible`, `@boettiger2015docker`.

## Core Idea

The entire project follows a *code-first* paradigm where virtually every source artifact (Rust ETL code, DuckDB SQL queries, CeTZ charts, Typst manuscript, BibTeX bibliography, aggregated CSVs, and container definitions) is **plain text**. Because everything is plain text, any file can be inspected, edited with any standard editor, diffed in Git, and automated end-to-end without relying on graphical interfaces or proprietary binary formats.

## Technical Pillars

1. **Plain-Text First Artifacts:**
   - Eliminates lock-in to proprietary software or manual GUI steps (SPSS, Excel, Word).
   - Ensures long-term durability and line-by-line auditability in version control.
2. **Deterministic Recipe Engine (`Just`):**
   - Each module (`etl/`, `warehouse/`, `analytics/`, `paper/`, and root) exposes its workflows through a `justfile`.
   - Replaces informal instructions or ad-hoc manual steps with executable, self-documenting recipes covering everything from `.sav` download to final PDF compilation.
3. **Rootless OCI Execution (`Podman`):**
   - Build, transformation, and typesetting environments run inside containers defined via `Containerfile`s in `infra/`.
   - Rootless Podman guarantees identical execution across machines without requiring root privileges and eliminates environment drift (*"works on my machine"*).

## Portability & OS Caveats (Bash / Linux vs. macOS & Windows)

- **Shell assumption:** Although `Just` is cross-platform, the project's `justfile` recipes execute shell commands written for **Bash**.
- **Primary target environment:** Developed and verified on **Fedora Aurora** (Linux); the recipes work out of the box across the broader Linux ecosystem.
- **Cross-platform execution:** The project is still runnable on **macOS** and **Windows** (e.g., on Windows via **WSL** with `podman`, `just`, and `bash` installed), though non-Linux hosts require slightly more initial setup than native Linux.
- **Paper framing:** Worth noting transparently in **Materials & Methods** (or as a reproducibility limitation/requirement in **Discussion**) as an honest scope boundary of the automation layer.

## Contrast for Discussion

Compared to traditional click-driven SPSS/Excel/Word workflows—where intermediate steps are opaque and hard to repeat—this approach turns every stage of the scientific lifecycle (ingestion, transformation, OLAP querying, charting, and typesetting) into auditable, re-executable code.
