# Why Rust Instead of Python (Prototype-to-Production Rationale)

- **Target article sections:** Materials & Methods *(pipeline design rationale)*, Discussion *(addressing the "Why Rust over Python?" reviewer question)*.
- **Suggested citations:** `@matsakis2014rust`, `@boettiger2015docker`, `@peng2011reproducible`.

## Core Idea

Critics may rightly note that **Python** is a simpler, faster language for exploratory data work—and in fact, **a large portion of this pipeline was originally developed and prototyped in Python**. However, once the transformation logic and data model stabilized, porting the pipeline to **Rust** delivered decisive advantages in packaging, reproducibility, and user experience.

## Key Arguments

1. **Right Tool for Each Phase:**
   - **Python for exploration:** Ideal for rapid prototyping, inspecting `.sav` schemas, and iterating on metrics.
   - **Rust for stable execution:** Once the process is stable, porting it to Rust (`cenagro-cli`) eliminates interpreter overhead, runtime version mismatches, and fragile `venv`/C-binding dependency trees (`pyreadstat`).
2. **Unified Developer & End-User Experience:**
   - Consolidating the pipeline into a single statically compiled binary inside a minimal OCI container (`226 MB` distroless production image) means any user with **Docker or Podman** installed can run the exact same command and workflow without local toolchain setup.
3. **Deterministic Reproducibility Across Machines:**
   - Because the containerized binary encapsulates the entire execution environment, anyone running the container can be confident they will obtain the **exact same results** as the original authors.
