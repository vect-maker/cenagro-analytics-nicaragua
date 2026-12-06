// Thin shared artifact definitions (charts & diagrams) across monograph, article, and slides.
// Artifacts are generated on demand into `paper/artifacts/` via `just paper render-artifacts`.

#let figures-data = (
  embudo: (
    number: 1,
    artifact: "fig1-embudo",
    title: [Embudo de Acceso al Crédito: Tasa de Entrada vs. Resolución Bancaria],
    label: "fig-embudo",
  ),
  fuentes: (
    number: 2,
    artifact: "fig2-fuentes",
    title: [Principales Fuentes de Financiamiento],
    label: "fig-fuentes",
  ),
  intensidad: (
    number: 3,
    artifact: "fig3-intensidad",
    title: [Intensidad Laboral Mediana por Escala y Acceso a Crédito],
    label: "fig-intensidad",
  ),
  estabilidad: (
    number: 4,
    artifact: "fig4-estabilidad",
    title: [Distribución de la Fuerza Laboral por Régimen Contractual],
    label: "fig-estabilidad",
  ),
  complejidad: (
    number: 5,
    artifact: "fig5-complejidad",
    title: [Densidad de Complejidad Productiva (Distribución Normalizada)],
    label: "fig-complejidad",
  ),
  vocacion: (
    number: 6,
    artifact: "fig6-vocacion",
    title: [Distribución del Uso de la Tierra según Acceso a Financiamiento],
    label: "fig-pasto",
  ),
)

#let diagrams-data = (
  ingest: (
    artifact: "diagram-ingest",
    title: [Flujo de Ingesta y Desacoplamiento Censal (SPSS -> Rust -> Parquet)],
  ),
  etl: (
    artifact: "diagram-etl",
    title: [Pipeline ETL Vectorizado en Rust (Apache DataFusion)],
  ),
  warehouse: (
    artifact: "diagram-warehouse",
    title: [Almacén Analítico en DuckDB y Publicación Reproducible],
  ),
)

/// Render a pre-generated chart artifact (300 dpi PNG)
#let fig-image(key, width: auto) = {
  let item = figures-data.at(key)
  image("artifacts/" + item.artifact + ".png", width: width)
}

/// Render a pre-generated diagram artifact (300 dpi PNG)
#let diagram-image(key, width: auto) = {
  let item = diagrams-data.at(key)
  image("artifacts/" + item.artifact + ".png", width: width)
}

/// Formatted caption with figure number for presentation slides
#let fig-caption(key) = {
  let item = figures-data.at(key)
  [Figura #item.number. #item.title.]
}

/// Short reference string (e.g. "Figura 1")
#let fig-ref(key) = {
  let item = figures-data.at(key)
  [Figura #item.number]
}
