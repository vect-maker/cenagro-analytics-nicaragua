#import "../metadata.typ": (
  authors,
  university,
  campus,
  area,
  department,
  career,
)

#let article-title = "Procesamiento reproducible y contenerizado de microdatos censales SPSS en un solo nodo con Rust, DataFusion y DuckDB"

#let lead-author = authors.at(0)
#let article-date = datetime.today(offset: -6)
#let months-es = (
  "enero", "febrero", "marzo", "abril", "mayo", "junio",
  "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre",
)
#let article-location = "Managua, " + str(article-date.day()) + " de " + months-es.at(article-date.month() - 1) + " de " + str(article-date.year())

#set document(
  title: article-title,
  author: lead-author.formal-name,
  date: article-date,
)

#set page(
  paper: "us-letter",
  margin: (top: 2.54cm, bottom: 2.54cm, left: 2.54cm, right: 2.54cm),
  footer: context {
    let i = counter(page).get().first()
    align(right, text(size: 10.5pt, fill: luma(80))[#i])
  },
)

#set text(
  font: "Liberation Serif",
  size: 12pt,
  lang: "es",
)

#show link: it => text(fill: rgb("#1a4d8f"), underline(it))

#set par(
  justify: true,
  leading: 0.7em,
  spacing: 1.05em,
)

#show heading.where(level: 1): it => block(
  width: 100%,
  above: 1.4em,
  below: 0.8em,
  text(weight: "bold", size: 13.5pt)[#it.body],
)

// ==========================================
// ENCABEZADO DEL ARTÍCULO CIENTÍFICO
// ==========================================
#align(center)[
  #set par(justify: false)
  #text(weight: "bold", size: 14pt)[
    #article-title
  ]

  #v(0.55em)
  #text(size: 10.5pt)[
    *#lead-author.formal-name* (#link("mailto:" + lead-author.email)[#lead-author.email], ORCID: #link("https://orcid.org/" + lead-author.orcid)[#lead-author.orcid])
  ]

  #v(0.35em)
  #text(size: 10pt, style: "italic", fill: luma(60))[
    #university, #campus \
    #area, Departamento de #department, #career \
    #article-location
  ]
]

#v(0.3em)
#line(length: 100%, stroke: 0.6pt + luma(160))
#v(0.2em)

// ==========================================
// INTRODUCCIÓN
// ==========================================
= Introducción

Los censos nacionales constituyen la columna vertebral de la evidencia empírica para el diseño de políticas públicas, la planificación territorial y la investigación socioeconómica en América Latina. En el sector rural nicaragüense, el IV Censo Nacional Agropecuario (CENAGRO 2011), ejecutado por el Instituto Nacional de Información de Desarrollo y el Ministerio Agropecuario y Forestal, consolidó el universo completo de 262,546 explotaciones agropecuarias y 394,068 parcelas distribuidas en 153 municipios y 17 departamentos, alcanzando una tabla principal de 380 variables @cenagro2013. Al igual que numerosas encuestas estadísticas oficiales de la región, estos microdatos se distribuyen en archivos binarios heredados de SPSS (`.sav`), un formato orientado a filas que preserva diccionarios semánticos valiosos, pero cuya estructura impone fricciones técnicas severas cuando se intenta auditar, transformar y analizar el censo completo de manera abierta y reproducible.

Históricamente, el procesamiento de microdatos censales en formato `.sav` ha dependido de licencias propietarias de software estadístico o de flujos mixtos en lenguajes interpretados como Python o R. Aunque bibliotecas como `pyreadstat` o `haven` facilitan la lectura de archivos SPSS, introducen dependencias externas en lenguaje C, entornos virtuales frágiles y un elevado consumo de memoria RAM al materializar tablas anchas en memoria, factores que comprometen la portabilidad y la reproducibilidad computacional a largo plazo @peng2011reproducible. En el extremo opuesto, la adopción de marcos distribuidos multinodo como Apache Spark o Hadoop para conjuntos censales de cientos de miles de registros suele resultar contraproducente: como demostraron #cite(<mcsherry2015cost>, form: "prose"), la sobrecarga de serialización y coordinación distribuida supera con frecuencia el costo real de cómputo cuando los datos caben cómodamente en la memoria de una sola máquina.

En los últimos años, el ecosistema de ingeniería de datos ha madurado hacia estándares abiertos que superan estas limitaciones mediante el procesamiento columnar en un solo nodo. La evidencia empírica sobre formatos de almacenamiento confirma que representaciones columnares como Apache Parquet reducen drásticamente la huella en disco y aceleran las lecturas selectivas mediante compresión por bloque y _predicate pushdown_ @zeng2023empirical. Sobre esta base, las arquitecturas *Lakehouse* organizadas en capas Medallón (Bronze, Silver y Gold), sin depender de plataformas externas ni clústeres distribuidos, permiten desacoplar la preservación cruda de los datos respecto a su refinamiento analítico @armbrust2021lakehouse @armbrust2020deltalake. Paralelamente, la consolidación de motores analíticos embebidos como DuckDB habilita consultas OLAP complejas y lecturas de copia cero directamente sobre archivos Parquet @raasveldt2019duckdb, mientras que Apache DataFusion ofrece un motor de ejecución vectorizada extensible sobre Apache Arrow @lamb2024datafusion. Al implementarse sobre Rust, un lenguaje de sistemas con garantías de seguridad de memoria en tiempo de compilación @matsakis2014rust, y empaquetarse en contenedores OCI portátiles @boettiger2015docker, estos componentes permiten reemplazar flujos fragmentados por binarios deterministas de alto rendimiento.

Sin embargo, la revisión de la literatura técnica y aplicada revela un vacío de conocimiento específico en la integración de estas tecnologías para el ámbito estadístico público. Si bien existen estudios individuales sobre el desempeño de formatos columnares @zeng2023empirical, motores vectorizados @lamb2024datafusion o bases OLAP embebidas @raasveldt2019duckdb, persiste una carencia de arquitecturas de referencia integrales, deterministas y ejecutables en un solo nodo que unifiquen la decodificación binaria nativa de archivos SPSS (`.sav`) sin dependencias C externas, la transformación tipada en capas Medallón mediante Rust y el modelado dimensional en DuckDB sobre microdatos censales latinoamericanos de alta dimensionalidad.

Esta brecha tecnológica da lugar a un problema práctico concreto para institutos nacionales de estadística, centros de investigación y analistas de datos en la región: la imposibilidad de auditar y reproducir íntegramente microdatos censales de cientos de columnas en hardware de consumo estándar sin incurrir en costos de licencias propietarias, fragilidad de entornos interpretados o sobreingeniería de clústeres distribuidos. En ausencia de un flujo unificado que preserve los metadatos semánticos del `.sav`, normalice sus códigos arbitrarios de valores perdidos y garantice tipificación estricta desde la ingesta, los análisis censales suelen fragmentarse en hojas de cálculo o scripts no versionados, dificultando la verificación independiente de los resultados empíricos.

Abordar este problema se justifica desde tres dimensiones complementarias. En el plano científico, el estudio materializa los principios de investigación computacional reproducible formulados por #cite(<peng2011reproducible>, form: "prose"), al garantizar trazabilidad determinista desde el archivo binario original hasta el almacén analítico y su publicación abierta con identificador persistente en Zenodo @miranda2026dataset. En el plano académico, aporta a la Ingeniería en Ciencias de Datos una arquitectura de referencia autocontenida en un único binario ejecutable en Rust y DuckDB, demostrando la viabilidad de procesar censos nacionales completos en estaciones de trabajo convencionales. En el plano social, la eliminación de barreras técnicas y de licenciamiento habilita la auditoría pública sin costo de los microdatos agropecuarios por parte de instituciones rectoras como el INIDE y universidades públicas, fortaleciendo la toma de decisiones basada en evidencia para el fomento productivo y la lucha contra la pobreza rural en Nicaragua @grun2021.

En coherencia con el vacío identificado y el problema formulado, la presente investigación plantea la siguiente pregunta científica: ¿Cómo diseñar e implementar una arquitectura analítica reproducible en un solo nodo basada en Rust (`ambers` y Apache DataFusion) y DuckDB que permita ingestar, transformar y consultar microdatos censales SPSS (`.sav`) con eficiencia y rigor determinista? Para dar respuesta a esta interrogante, el objetivo general del estudio consiste en diseñar y validar una arquitectura analítica reproducible en un solo nodo basada en Rust (`ambers` y Apache DataFusion) y DuckDB para la ingesta, transformación columnar Medallón y modelado OLAP de microdatos censales SPSS (`.sav`), utilizando como caso de validación empírica el universo completo del IV CENAGRO 2011 de Nicaragua, complementada con orquestación en contenedores y herramientas declarativas para su divulgación reproducible.

// ==========================================
// REFERENCIAS
// ==========================================
= Referencias

#bibliography("../references.bib", style: "apa", title: none)
