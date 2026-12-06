# UNIVERSIDAD NACIONAL AUTÓNOMA DE NICARAGUA, MANAGUA
**UNAN - MANAGUA**

## CURSO DE REDACCIÓN Y PUBLICACIÓN DE ARTÍCULO CIENTÍFICO
**Unidad I. Fundamentos de la publicación científica**  
**Actividad 2.1 Diagnóstico de potencial publicable del artículo científico**  
*Diagnóstico completado a partir del proyecto integrador CENAGRO 2011 (`paper/`, `etl/`, `warehouse/`, `analytics/` [archivado]) y las guías en `docs/references/guides/`*

---

### 1. Presentación

Documento diagnóstico correspondiente a la **Actividad 2.1**, elaborado sobre el proyecto concluido *"Impacto del Financiamiento en el Empleo y la Diversificación Productiva de Explotaciones Agropecuarias Nicaragüenses"*, delimitado ahora hacia un artículo científico de **Ciencia de Datos y Metodología** centrado en la arquitectura reproducible de procesamiento censal.

---

### 2. Competencia de la unidad

Diagnostica el potencial publicable de una investigación, tesis, proyecto o experiencia académica mediante la delimitación temática, identificación del problema, argumentación de su relevancia científica, exploración de revistas pertinentes y definición preliminar del enfoque del manuscrito, aplicando principios de integridad académica y uso responsable de fuentes.

---

### 3. Ruta de aprendizaje

#### Momento 1. Reconozca su punto de partida

**Matriz de preselección**

| Posible investigación o experiencia | Estado | Resultados disponibles | Relevancia actual | Posibilidad inicial de artículo |
| :--- | :--- | :--- | :--- | :--- |
| **Opción 1:** Arquitectura *Modern Data Stack* en un solo nodo (Rust + `ambers` + DataFusion + DuckDB + Evidence.dev) para microdatos censales | Concluida (`cenagro-cli` en `etl/`, warehouse en `sql/`, portal BI en `analytics/`, contenedores en `infra/` y Zenodo DOI) | Pipeline reproducible completo: descarga e ingesta pura en Rust de `.sav` (`262,546` fincas, `394,068` parcelas, `380` columnas), transformación vectorizada en `~7.4s`, almacén DuckDB y validación empírica sobre CENAGRO 2011 | Alta (resuelve el cuello de botella técnico y de reproducibilidad de censos nacionales distribuidos en `.sav`) | **Alta** (aporte metodológico y de ingeniería abierto, medible y alineado con Ingeniería en Ciencias de Datos) |
| **Opción 2:** Impacto del financiamiento en el empleo y la diversificación productiva (CENAGRO 2011) | Concluida (`docs/main.pdf` y `paper/data/*.csv`) | Evidencia empírica del embudo crediticio (`15.9%` vs. `92.6%`), intensidad laboral y uso del suelo | Alta (enfoque de economía agraria) | **Alta** (útil como caso de validación dentro de la Opción 1 o como artículo agrario paralelo) |
| **Opción 3:** Sistematización de integración curricular en Ciencia de Datos (CITG013) | Concluida (Capítulo IV de `paper/main.typ`) | Matriz de articulación de 6 asignaturas | Media (ámbito docente-curricular) | **Baja** (menor alcance disciplinar) |

**Opción seleccionada:** **Opción 1** — *Arquitectura reproducible de Modern Data Stack en un solo nodo para el procesamiento de microdatos censales agropecuarios (CENAGRO 2011)*.

---

#### Momento 2. Analice el potencial publicable

**Sobre la base investigativa**
* **¿Problema claramente identificado?** Sí: los censos nacionales suelen publicarse en archivos binarios heredados SPSS (`.sav`) de gran ancho (`380` columnas) cuyo procesamiento con herramientas tradicionales es lento, dependiente de licencias propietarias y difícil de reproducir.
* **¿Datos y evidencias suficientes?** Sí: métricas de ejecución reales sobre el universo censal completo (`262,546` registros de explotaciones y `394,068` registros de parcelas convertidos a Parquet en Rust y transformados en `~7.4s`), además de la validación empírica de seis indicadores agrarios en DuckDB.
* **¿Aportan información relevante?** Sí: demuestran que un flujo contenerizado sin dependencias C (`cenagro-cli` con `ambers` + `Apache DataFusion` + `DuckDB`) procesa censos completos en hardware de consumo estándar (`Intel Core i7`, `16 GB RAM`) sin clústeres distribuidos.
* **¿Vigencia e interés académico?** Sí: responde directamente al movimiento de ciencia abierta, reproducibilidad computacional y modernización de la gestión pública basada en datos.
* **¿Qué aporta el estudio?** Una metodología y arquitectura de referencia (*end-to-end*, código abierto y contenedorizada con Podman, Just y Typst) validada sobre datos censales oficiales.

**Sobre las condiciones del manuscrito**
* **¿Mensaje científico central identificable?** Sí: es posible reemplazar flujos fragmentados y pesados por una arquitectura columnar unificada en Rust, DuckDB y herramientas declarativas (`Evidence.dev` y `Typst`), logrando reproducibilidad determinista y tiempos sub-10 segundos en un solo nodo.
* **¿Posible delimitar a un aspecto específico?** Sí: enfocar el artículo en el **diseño metodológico, la arquitectura de ingeniería de datos y su validación** sobre CENAGRO 2011, usando los hallazgos de crédito/empleo/suelo como caso de prueba aplicado.
* **¿Literatura científica disponible?** Sí: literatura de sistemas columnares/OLAP, reproducibilidad científica y el marco censal/agrario de validación (`@cenagro2013`, `@miranda2026dataset`, `@boucher2008`, `@boserup1965`), ampliable con referencias técnicas formales de Apache Arrow, DataFusion y DuckDB.
* **¿Uso ético y legal de datos?** Sí: microdatos censales públicos oficiales del INIDE/MAGFOR y dataset procesado publicado en Zenodo bajo DOI `10.5281/zenodo.20652059` (`@miranda2026dataset`).
* **¿Autoría responsable?** Sí: cuatro coautores estudiantes de Ingeniería en Ciencias de Datos (José Daniel Miranda Pérez, Kendall Ezequiel Aguilar Rodríguez, Ricardo Alberto Oyarzo Morales y Luis David Medrano Dávila) y tutor académico (MSc. Deyvi Antonio López Rojas), todos con ORCID.

---

#### Momento 3. Delimite la propuesta de artículo

* **Investigación de origen:** Trabajo de investigación derivado de producto integrador de componentes curriculares (*Impacto del Financiamiento en el Empleo y la Diversificación Productiva de Explotaciones Agropecuarias Nicaragüenses*, UNAN-Managua, 2026).
* **Tema amplio:** Ingeniería de datos, arquitecturas analíticas columnares (*Modern Data Stack*) y ciencia abierta reproducible.
* **Aspecto específico que se comunicará:** Diseño, implementación y validación de un pipeline determinista en un solo nodo (CLI unificado en Rust con `ambers` + `Apache DataFusion`, bodega dimensional en DuckDB, BI declarativo en Evidence.dev y publicación tipográfica en Typst) para ingesta y análisis de microdatos censales SPSS (`.sav`).
* **Unidad de análisis o población:** Microdatos censales oficiales del IV CENAGRO 2011 (`262,546` registros de explotaciones con `380` columnas y `394,068` registros de parcelas), utilizados como carga de prueba y validación analítica.
* **Contexto territorial o institucional:** República de Nicaragua (datos del INIDE/MAGFOR procesados en el entorno académico de la UNAN-Managua).
* **Período, si es pertinente:** Ciclo censal `2010–2011` como conjunto de datos de validación; desarrollo tecnológico `2026`.
* **Tema delimitado del artículo:** *Arquitectura reproducible en un solo nodo para la ingesta y análisis OLAP de microdatos censales SPSS mediante Rust, Apache DataFusion y DuckDB: validación con el IV CENAGRO de Nicaragua*.

---

#### Momento 4. Identifique el problema científico del manuscrito

Los censos nacionales en América Latina suelen distribuirse en archivos binarios heredados SPSS (`.sav`) de alta dimensionalidad, cuyo procesamiento en flujos tradicionales basados en herramientas propietarias o scripts interpretados presenta altos tiempos de lectura, fragilidad de dependencias y escasa reproducibilidad computacional. Aunque existen motores columnares modernos en memoria y almacenes OLAP embebidos, persiste una brecha práctica sobre cómo integrarlos de forma unificada, determinista y auditada en hardware de consumo estándar sin recurrir a infraestructura distribuida costosa. Esta investigación aborda dicho vacío mediante el diseño y validación de una arquitectura *Modern Data Stack* en un solo nodo —orquestada con Podman y Just— que unifica la descarga, conversión nativa de `.sav` a Parquet sin dependencias C (`ambers`), transformación vectorizada en Rust (`Apache DataFusion` en `~7.4` segundos) y modelado dimensional en DuckDB sobre los `262,546` registros censales del IV CENAGRO 2011.

---

#### Momento 5. Argumente la relevancia científica

La relevancia científica del trabajo reside en demostrar metodológicamente que la reproducibilidad integral de microdatos censales masivos —desde la fuente binaria original hasta las figuras científicas y el portal analítico— puede alcanzarse en una computadora portátil estándar mediante estándares columnares abiertos (Apache Arrow y Parquet). En el plano académico, aporta una arquitectura de referencia para la Ingeniería en Ciencias de Datos que elimina dependencias mixtas frágiles al consolidar la ingesta, transformación y validación en un único binario tipado en Rust (`cenagro-cli`), acompañado de código versionado y un conjunto de datos normalizado con DOI permanente en Zenodo. El problema mantiene plena actualidad ante la necesidad de los institutos estadísticos y universidades de publicar análisis transparentes y auditables con presupuestos computacionales limitados. Los resultados benefician directamente a investigadores en ciencia de datos aplicada, ingenieros de datos, institutos nacionales de estadística (como INIDE), organismos públicos del sector agropecuario y comunidades de ciencia abierta que requieren procesar encuestas y censos heredados de manera rápida y replicable.

---

#### Momento 6. Formule el objetivo general

> *Diseñar y validar una arquitectura analítica reproducible en un solo nodo basada en Rust, Apache DataFusion y DuckDB para la ingesta, transformación columnar y divulgación abierta de microdatos censales SPSS, utilizando como caso de validación el IV CENAGRO 2011 de Nicaragua.*

*(Correspondencia verificada: problema de reproducibilidad y rendimiento en archivos `.sav` → objetivo metodológico → evidencia de pipeline `~7.4s` + validación empírica en DuckDB → artículo metodológico/de ingeniería de datos.)*

---

#### Momento 7. Explore posibles revistas científicas

| Criterio | Revista 1 | Revista 2 | Revista 3 |
| :--- | :--- | :--- | :--- |
| **Nombre** | *Revista Científica Estelí* (FAREM-Estelí, UNAN-Managua) | *Enfoque UTE* (Universidad UTE, Ecuador) | *SoftwareX* (Elsevier) |
| **Área temática** | Multidisciplinaria (tecnología, medio ambiente, desarrollo humano y ciencias sociales) | Ingeniería y Tecnología (incluye Ciencias de la Computación e Ingeniería Agropecuaria) | Software científico reproducible, arquitectura y cómputo abierto |
| **Alcance** | Nacional (Nicaragua) y latinoamericano | Regional e internacional | Internacional |
| **Tipo de artículos** | Artículos científicos originales, ensayos y sistematizaciones | Artículos técnico-científicos originales | Artículos breves de software (*Original Software Publication*) |
| **Indexación o directorios** | Latindex Catálogo 2.0, CAMJOL, DOAJ, Dialnet, Portal UNAN-Managua | SciELO, Web of Science (ESCI), Redalyc, DOAJ, REDIB, Latindex | Scopus, Web of Science (SCIE), DOAJ, Inspec |
| **Idioma** | Español | Español e inglés | Inglés |
| **Frecuencia** | Trimestral | Trimestral (con *Online First*) | Publicación continua |
| **Normas para autores revisadas** | Pendiente de revisión detallada antes del envío | Pendiente de revisión detallada antes del envío | Pendiente de revisión detallada antes del envío |
| **Pertinencia temática** | **Alta** | **Alta** | **Media-Alta** *(requiere idioma inglés y APC)* |

**Selección preliminar y justificación:** Se selecciona preliminarmente ***Enfoque UTE*** como objetivo principal de alcance internacional en español/acceso abierto diamante (indexada en SciELO, Web of Science ESCI, Redalyc y DOAJ, y que cubre explícitamente Ciencias de la Computación e Ingeniería Agropecuaria), manteniendo ***Revista Científica Estelí*** (UNAN-Managua) como alternativa institucional/nacional directa. Si se decide redactar una versión en inglés centrada en el paquete `cenagro-cli`, ***SoftwareX*** constituye la opción internacional especializada en software científico.

---

#### Momento 8. Defina el enfoque inicial del manuscrito

* **Enfoque preliminar:** Análisis metodológico y de ingeniería de datos con validación empírica aplicada (*estudio de validación sobre caso real*).
* **Mensaje científico central:** Consolidar la descarga, decodificación nativa de `.sav` (`ambers`) y transformación vectorizada (`Apache DataFusion`) en un único CLI en Rust acoplado a DuckDB, Evidence.dev y Typst permite procesar censos agropecuarios completos en segundos en un solo nodo con reproducibilidad total.
* **Principal aporte esperado:** Proveer una arquitectura abierta, contenerizada y replicable para transformar microdatos estadísticos heredados (`.sav`) en almacenes analíticos OLAP y productos científicos auditables, demostrada sobre las `262,546` explotaciones del IV CENAGRO 2011.

---

#### Momento 9. Revise el uso responsable de fuentes

* **Estado verificado en `paper/references.bib` y `paper/main.typ`:**
  * Las `11` referencias actuales fueron auditadas con `bib_lint.py` (`0` errores, `0` advertencias), Crossref API, Zenodo API y cotejo con las transcripciones oficiales locales en `docs/references/cited/`.
  * El manuscrito utiliza estilo **APA 7.ª edición** en Typst (`#bibliography("references.bib", style: "apa")`), alineado con [docs/references/guides/guia-normas-apa-7a-edicion.md](references/guides/guia-normas-apa-7a-edicion.md); el `.bib` puede importarse en **Zotero** ([docs/references/guides/tutorial-completo-zotero.md](references/guides/tutorial-completo-zotero.md)) o **Mendeley** ([docs/references/guides/tutorial-completo-mendeley.md](references/guides/tutorial-completo-mendeley.md)) si se requiere envío en Word/Google Docs.
  * **Pendiente al redactar el artículo metodológico:** Incorporar citas técnicas verificadas para los componentes centrales de la arquitectura (DuckDB, Apache Arrow / DataFusion y publicación reproducible) y retirar los capítulos curriculares propios de la monografía.

---

#### Momento 10. Revise y entregue

1. **Título preliminar:** *Arquitectura reproducible en un solo nodo para la ingesta y análisis OLAP de microdatos censales SPSS mediante Rust, Apache DataFusion y DuckDB: validación con el IV CENAGRO de Nicaragua*.
2. **Nivel de avance:** Arquitectura implementada y verificada en producción local (`cenagro-cli` + DuckDB + Evidence.dev + Typst), monografía base compilada (`docs/main.pdf`) y dataset depositado en Zenodo (`10.5281/zenodo.20652059`).
3. **Siguiente paso:** Crear un punto de entrada derivado en Typst (`paper/article.typ`) bajo estructura **IMRyD** y formato APA 7.ª / *Enfoque UTE*, reutilizando `paper/charts.typ`, `paper/data/` y `paper/references.bib`, y guardar el entregable del curso como `Producto1_SuNombre`.

---

### 7. Producto esperado (Lista de verificación)

1. **Identificación de la investigación base:** Completado (Momento 1 y 3).
2. **Nivel de avance:** Arquitectura y monografía base concluidas y verificadas.
3. **Título preliminar:** Definido (Momento 10).
4. **Delimitación temática:** Completado (Momento 3).
5. **Identificación del problema:** Completado (`~134` palabras, Momento 4).
6. **Justificación preliminar de relevancia científica:** Completado (`~167` palabras, Momento 5).
7. **Objetivo general:** Formulado (Momento 6).
8. **Exploración de revistas afines:** Completado con 3 revistas reales verificadas (Momento 7).
9. **Selección preliminar de una revista:** *Enfoque UTE* (con *Revista Científica Estelí* como alternativa nacional) (Momento 7).
10. **Definición inicial del enfoque del manuscrito:** Análisis metodológico con validación empírica aplicada (Momento 8).
11. **Uso responsable de fuentes y citación académica:** Auditado en `references.bib` (Momento 9).
12. **Referencias utilizadas:** Ver sección *Referencias* abajo.

---

### Referencias utilizadas

* Asamblea Nacional de la República de Nicaragua. (2007). *Ley No. 640: Ley Creadora del Banco de Fomento a la Producción (PRODUZCAMOS)*. La Gaceta, Diario Oficial, No. 223, 20 de noviembre de 2007.
* Boserup, E. (1965). *The conditions of agricultural growth: The economics of agrarian change under population pressure*. Aldine Publishing Company.
* Boucher, S. R., Barham, B. L., & Carter, M. R. (2005). The impact of “market-friendly” reforms on credit and land markets in Honduras and Nicaragua. *World Development*, 33(1), 107–128. https://doi.org/10.1016/j.worlddev.2004.09.004
* Boucher, S. R., Carter, M. R., & Guirkinger, C. (2008). Risk rationing and wealth effects in credit markets: Theory and implications for agricultural development. *American Journal of Agricultural Economics*, 90(2), 409–423. https://doi.org/10.1111/j.1467-8276.2007.01116.x
* Feder, G., Lau, L. J., Lin, J. Y., & Luo, X. (1990). The relationship between credit and productivity in Chinese agriculture: A microeconomic model of disequilibrium. *American Journal of Agricultural Economics*, 72(5), 1151–1157. https://doi.org/10.2307/1242524
* Gobierno de Reconciliación y Unidad Nacional. (2021). *Plan Nacional de Lucha contra la Pobreza para el Desarrollo Humano 2022-2026*. Gobierno de Reconciliación y Unidad Nacional.
* Instituto Nacional de Información de Desarrollo (INIDE) & Ministerio Agropecuario y Forestal (MAGFOR). (2013). *IV Censo Nacional Agropecuario (IV CENAGRO): Aspectos metodológicos*. INIDE.
* Lin, B. B. (2011). Resilience in agriculture through crop diversification: Adaptive management for environmental change. *BioScience*, 61(3), 183–193. https://doi.org/10.1525/bio.2011.61.3.4
* Miranda Pérez, J. D. (2026). *Processed Dataset: CENAGRO 2011 (Nicaragua) - Agricultural Financing and Labor Impact* (Version 1.0.0) [Data set]. Zenodo. https://doi.org/10.5281/zenodo.20652059
* Seven, Ü., & Tumen, S. (2020). Agricultural credits and agricultural productivity: Cross-country evidence. *The Singapore Economic Review*, 65(supp01), 161–183. https://doi.org/10.1142/s0217590820440014
* Stiglitz, J. E., & Weiss, A. (1981). Credit rationing in markets with imperfect information. *The American Economic Review*, 71(3), 393–410.

---

### 8. Autoevaluación

| Indicador | Sí | Parcialmente | Debo mejorar |
| :--- | :---: | :---: | :---: |
| Seleccioné una investigación con resultados susceptibles de comunicación científica. | ☑ | ☐ | ☐ |
| Delimité el tema del posible artículo. | ☑ | ☐ | ☐ |
| Identifiqué claramente el problema. | ☑ | ☐ | ☐ |
| Argumenté la relevancia científica. | ☑ | ☐ | ☐ |
| Formulé un objetivo coherente. | ☑ | ☐ | ☐ |
| Exploré revistas relacionadas con el tema. | ☑ | ☐ | ☐ |
| Seleccioné preliminarmente una revista pertinente. | ☑ | ☐ | ☐ |
| Definí el enfoque del manuscrito. | ☑ | ☐ | ☐ |
| Revisé las citas y referencias. | ☑ | ☐ | ☐ |
| Revisé la originalidad y calidad académica del texto. | ☐ | ☑ | ☐ |
