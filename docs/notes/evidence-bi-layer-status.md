# Evidence.dev Interactive Layer (Deprecated / Unmaintained Status)

- **Target article sections:** Materials & Methods *(scope boundary)*, Discussion / Future Work *(stakeholder dissemination)*.
- **Public URL (still live):** `https://cenagro-analytics-ni.netlify.app` (`analytics/`).

## Current Status

The **Evidence.dev** web portal under `analytics/` is **deprecated (no longer actively maintained)** in the current phase of the project. Although the deployed static site still works and could be updated, maintaining a BI frontend is outside the primary scope of this article, which focuses on **demonstrating the data-processing methodology** (SPSS `.sav` → Rust → Medallion Parquet → DuckDB).

## Architectural Role & Stakeholder Value

Even though it is not actively maintained, Evidence.dev illustrates how the **Gold** layer can be exposed to non-technical stakeholders at minimal cost:

1. **Static aggregation distribution:** Evidence compiles SQL queries against the warehouse at build time into static assets, shipping **only the pre-aggregated data required for each chart** rather than exposing the full underlying database.
2. **Low-cost public hosting:** Because the output is a static site (hosted on Netlify), it requires zero backend database servers or runtime compute.
3. **Interactive exploration:** Provides clean charts, basic filtering, and page navigation—demonstrating a practical, low-cost delivery mechanism for sharing census insights with policymakers and the public in a real-world institutional setting.
