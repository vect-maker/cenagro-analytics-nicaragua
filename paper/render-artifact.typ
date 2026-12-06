// Standalone artifact renderer for generating 300 dpi PNGs
// Usage: typst compile --root paper --font-path paper/fonts --format png --ppi 300 --input item=<name> paper/render-artifact.typ paper/artifacts/<name>.png

#import "charts.typ": (
  chart-embudo,
  chart-fuentes,
  chart-intensidad,
  chart-estabilidad,
  chart-complejidad,
  chart-vocacion,
)
#import "diagrams/diagram-ingest.typ": diagram-ingest
#import "diagrams/diagram-etl.typ": diagram-etl
#import "diagrams/diagram-warehouse.typ": diagram-warehouse

#set page(width: auto, height: auto, margin: 4pt, fill: none)
#set text(font: ("Liberation Sans", "Montserrat"), size: 10pt)

#let item = sys.inputs.at("item", default: "")

#let artifacts = (
  "fig1-embudo": chart-embudo(),
  "fig2-fuentes": chart-fuentes(),
  "fig3-intensidad": chart-intensidad(),
  "fig4-estabilidad": chart-estabilidad(),
  "fig5-complejidad": chart-complejidad(),
  "fig6-vocacion": chart-vocacion(),
  "diagram-ingest": diagram-ingest(),
  "diagram-etl": diagram-etl(),
  "diagram-warehouse": diagram-warehouse(),
)

#assert(item in artifacts, message: "Unknown artifact item: '" + item + "'")
#artifacts.at(item)
