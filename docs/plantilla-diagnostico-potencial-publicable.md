# CURSO DE REDACCIÓN Y PUBLICACIÓN DE ARTÍCULO CIENTÍFICO
**Unidad I. Fundamentos de la publicación científica**  
**Actividad 2.2 Encuentro sincrónico de acompañamiento y orientación al Producto de Unidad I**

## PLANTILLA PARA EL DIAGNÓSTICO DE POTENCIAL PUBLICABLE DEL ARTÍCULO CIENTÍFICO

---

### I. Datos generales
* **Nombre del participante:** José Daniel Miranda Pérez
* **Área de conocimiento o disciplina:** Ingeniería en Ciencias de Datos / Ciencia de Datos Aplicada
* **Institución o unidad académica:** Universidad Nacional Autónoma de Nicaragua, Managua (UNAN-Managua)
* **Fecha:** 6 de diciembre de 2026

---

### II. Investigación base seleccionada

#### 2.1 Título de la investigación, tesis, proyecto o experiencia académica
*Impacto del Financiamiento en el Empleo y la Diversificación Productiva de Explotaciones Agropecuarias Nicaragüenses* (Proyecto Integrador CENAGRO 2011; repositorio reproducible con pipeline ETL en Rust `cenagro-cli`, almacén analítico en DuckDB, manuscrito en Typst y conjunto de datos depositado en Zenodo).

#### 2.2 Tipo de trabajo
- [x] Investigación concluida
- [ ] Tesis
- [x] Proyecto de investigación
- [ ] Estudio institucional
- [ ] Experiencia académica sistematizada
- [ ] Otro:

#### 2.3 Nivel de avance
- [x] Concluido
- [x] Resultados finales disponibles
- [ ] Resultados parciales consolidados
- [ ] En proceso de análisis

**Explique brevemente:**  
La investigación base y su infraestructura tecnológica están concluidas y verificadas de extremo a extremo: la ingesta nativa de los tres archivos binarios `.sav` del IV CENAGRO 2011 (`262,546` explotaciones agropecuarias y `394,068` parcelas) a capa Bronze Parquet (`3.20 s` en producción frente a `37.48 s` en perfil `debug`), la transformación columnar vectorizada con Rust y Apache DataFusion a capa Silver (`600.04 ms` en producción frente a `7.08 s` en perfil `debug`), el almacén analítico Gold en DuckDB, la exportación determinista de datos a CSV, la compilación de la monografía base en Typst y la publicación abierta del conjunto de datos procesado en Zenodo (`doi:10.5281/zenodo.20652059`).

---

### III. Valoración inicial del potencial publicable

#### 3.1 ¿Qué resultados relevantes posee la investigación?
Posee un pipeline reproducible en un solo nodo que elimina por completo las dependencias de Python y los entornos mixtos mediante un único binario CLI en Rust (`cenagro-cli` con subcomandos `download`, `ingest` y `transform`), empaquetado en un contenedor OCI ejecutable con Podman o cualquier motor Docker. Integrado con `ambers`, Apache DataFusion, DuckDB y Typst, procesa `262,546` fincas y `380` variables en `600.04 ms` en compilación de producción (`3.20 s` de ingesta; `7.08 s` y `37.48 s` en perfil `debug`), preserva la trazabilidad de metadatos SPSS y valida métricas de financiamiento rural, empleo y diversificación productiva sobre el universo censal.

#### 3.2 ¿Cuál considera que es el principal aporte de esos resultados?
Demostrar que una arquitectura *Modern Data Stack* en un solo nodo (basada en almacenamiento columnar abierto Apache Arrow/Parquet, ejecución contenerizada y compilación científica reproducible) permite transformar microdatos censales heredados en formato SPSS (`.sav`) en hallazgos estadísticos auditables sin requerir clústeres distribuidos ni software estadístico propietario.

#### 3.3 ¿Qué comunidad académica o profesional podría interesarse en ellos?
Investigadores en ciencia de datos aplicada, ingenieros de datos, especialistas en cómputo reproducible, institutos nacionales de estadística (como el INIDE), economistas agrarios que trabajan con censos públicos y equipos universitarios que requieren procesar grandes encuestas oficiales con recursos computacionales locales limitados.

#### 3.4 ¿Por qué considera que estos resultados mantienen relevancia científica?
Porque la mayoría de los censos y encuestas oficiales en América Latina continúan distribuyéndose en formatos binarios heredados (`.sav`) y analizándose mediante scripts manuales poco reproducibles. Aportar una arquitectura abierta, medida empíricamente y respaldada por un conjunto de datos con DOI en Zenodo resuelve una brecha vigente de transparencia y eficiencia computacional.

---

### IV. Propuesta preliminar del artículo

#### 4.1 Título preliminar
*Arquitectura reproducible en un solo nodo para la ingesta y análisis OLAP de microdatos censales SPSS mediante Rust, Apache DataFusion y DuckDB: validación con el IV CENAGRO de Nicaragua*

*(El título es provisional y podrá modificarse durante el proceso de escritura.)*

#### 4.2 Delimitación temática
* **Tema general:** Ingeniería de datos reproducible y procesamiento analítico de microdatos censales en un solo nodo.
* **Aspecto específico:** Diseño, implementación y evaluación de rendimiento y trazabilidad de un pipeline unificado en Rust (`ambers` + Apache DataFusion) acoplado a DuckDB y Typst para transformar archivos binarios `.sav` en almacenes columnares y figuras científicas auditables.
* **Población o unidad de análisis:** `262,546` Explotaciones Agropecuarias (EA) y `394,068` registros de parcelas del universo censal procesado, junto con los artefactos y tiempos de ejecución del pipeline.
* **Contexto territorial o institucional:** República de Nicaragua; microdatos oficiales del Instituto Nacional de Información de Desarrollo (INIDE) y el Ministerio Agropecuario y Forestal (MAGFOR), desarrollados desde la UNAN-Managua.
* **Período, cuando corresponda:** Datos censales correspondientes al año agrícola 2010–2011 (IV CENAGRO, levantado entre mayo y junio de 2011) y arquitectura tecnológica ejecutada y validada en 2026.

**Redacción del tema delimitado:**  
Diseño y validación empírica de una arquitectura reproducible en un solo nodo basada en Rust (`ambers` y Apache DataFusion), almacenamiento columnar Parquet, DuckDB y Typst para la ingesta, normalización y análisis OLAP de los microdatos binarios `.sav` de `262,546` explotaciones agropecuarias del IV Censo Nacional Agropecuario (2011) de Nicaragua.

---

### V. Identificación preliminar del problema

**Redacción:**  
En América Latina, una proporción sustancial de los censos y encuestas nacionales oficiales continúa publicándose en formatos binarios propietarios heredados como SPSS (`.sav`), lo que dificulta la interoperabilidad abierta, exige lecturas orientadas a filas y conlleva pérdida frecuente de metadatos semánticos al migrar hacia entornos analíticos modernos. Aunque la literatura y la práctica en ingeniería de datos disponen de estándares columnares abiertos como Apache Arrow y Parquet, así como de motores analíticos embebidos como Apache DataFusion y DuckDB, las implementaciones habituales sobre microdatos censales suelen depender de scripts exploratorios en Python o R difíciles de auditar, con entornos mixtos frágiles y sin trazabilidad automatizada desde el archivo binario original hasta las figuras publicadas. En Nicaragua, si bien existen estudios agrarios y tabulados oficiales del IV Censo Nacional Agropecuario (IV CENAGRO 2011), persiste el vacío metodológico de contar con una arquitectura abierta, tipada y reproducible en un solo nodo que integre la decodificación directa de archivos `.sav`, la unión relacional de explotaciones y parcelas y la exportación determinista de indicadores hacia manuscritos científicos. Esta investigación aborda dicho vacío mediante el diseño y validación empírica del CLI `cenagro-cli` en Rust acoplado a DuckDB y Typst, demostrando la transformación completa de `262,546` explotaciones agropecuarias en segundos con reproducibilidad integral.

---

### VI. Justificación preliminar de relevancia científica

**Redacción:**  
La relevancia científica de esta propuesta radica en formalizar y validar empíricamente un patrón metodológico para la reproducibilidad integral de microdatos estadísticos oficiales en un solo nodo computacional, cerrando la brecha entre la preservación archivística de archivos `.sav` y la analítica columnar moderna. Al consolidar la descarga, la decodificación binaria con preservación de diccionarios en JSON (`ambers`), la transformación vectorizada en memoria (`Apache DataFusion`) y la consulta OLAP (`DuckDB`) dentro de un flujo contenerizado y determinista, el estudio aporta evidencia medible de que no es necesario recurrir a infraestructura distribuida ni a licencias propietarias para auditar censos nacionales completos. En el plano académico, el trabajo ofrece a la comunidad de Ingeniería en Ciencias de Datos una arquitectura de referencia abierta (respaldada por código fuente público y un conjunto de datos normalizado con identificador permanente en Zenodo) que puede replicarse en tesis, asignaturas y proyectos de investigación aplicada. El tema mantiene plena actualidad frente a las exigencias internacionales de ciencia abierta, transparencia algorítmica y trazabilidad de datos en publicaciones científicas. Su utilidad social y profesional alcanza directamente a institutos nacionales de estadística (como el INIDE), investigadores agrarios, analistas de políticas públicas y equipos técnicos con presupuestos de cómputo limitados, quienes podrán adoptar esta metodología para convertir encuestas heredadas en activos analíticos verificables y reutilizables.

---

### VII. Objetivo general preliminar

**Objetivo:**  
Diseñar y validar una arquitectura analítica reproducible en un solo nodo basada en Rust (`ambers` y Apache DataFusion), almacenamiento columnar Parquet y DuckDB para la ingesta, transformación relacional y generación auditable de resultados científicos a partir de microdatos censales SPSS, tomando como caso de validación el IV CENAGRO 2011 de Nicaragua.

---

### VIII. Exploración inicial de revistas científicas

| Criterio | Revista 1 | Revista 2 | Revista 3 |
| :--- | :--- | :--- | :--- |
| **Nombre** | *Enfoque UTE* | *Revista Científica Estelí* | *Nexo Revista Científica* |
| **Institución editora** | Universidad UTE | UNAN-Managua (FAREM-Estelí) | Universidad Nacional de Ingeniería (UNI) |
| **País** | Ecuador | Nicaragua | Nicaragua |
| **Área temática** | Ingeniería y Tecnología (Ciencias de la Computación e Ingeniería Agrícola) | Multidisciplinaria (tecnología, medio ambiente y desarrollo humano) | Ciencias de la Ingeniería y Tecnología |
| **Enfoque y alcance** | Artículos técnico-científicos con rigor metodológico y aporte aplicado en ingeniería | Investigaciones científicas y sistematizaciones con impacto nacional y regional | Investigaciones originales en ingeniería, arquitectura, tecnología y sistemas aplicados |
| **Tipo de artículo aceptado** | Artículos originales de investigación (5,500–6,500 palabras) y revisión; plantilla Word o LaTeX | Artículos científicos originales (15–20 páginas en Word `.docx`) | Artículos científicos originales y de revisión (Word `.doc`/`.docx`) |
| **Indexación/directorios** | SciELO, Web of Science (ESCI), Redalyc, DOAJ, Latindex Catálogo 2.0 | Latindex Catálogo 2.0, DOAJ, CAMJOL, Dialnet, REDIB, AmeliCA | DOAJ, Latindex Catálogo, CAMJOL, Dialnet, BIBLAT, Periódica |
| **Idioma** | Español e inglés | Español | Español (resumen en español e inglés) |
| **Pertinencia para mi artículo** | **Alta** (Acceso Abierto Diamante, $0 APC; cubre computación y agro) | **Alta** (Acceso Abierto Diamante, $0 APC; alineación institucional directa) | **Alta** (Acceso Abierto Diamante, $0 APC; especializada en ingeniería en Nicaragua) |

#### 8.1 Revista seleccionada preliminarmente
**Nombre:** *Enfoque UTE* (Universidad UTE, Ecuador), manteniendo a *Revista Científica Estelí* (UNAN-Managua) como alternativa nacional/institucional directa.

#### 8.2 Justificación de la selección
Existe una correspondencia directa entre el artículo propuesto y el enfoque de *Enfoque UTE*, ya que la revista publica investigaciones técnico-científicas en **Ciencias de la Computación/Informática** e **Ingeniería Agrícola**, exactamente la intersección disciplinaria de nuestro trabajo. Además, ofrece acceso abierto diamante ($0 de costo por procesamiento), acepta manuscritos en español, cuenta con sólida indexación internacional (SciELO, Web of Science ESCI, Redalyc y DOAJ) y admite envío mediante plantilla oficial en LaTeX o Word, lo cual se adapta a nuestro flujo de trabajo reproducible desde código.

---

### IX. Definición inicial del enfoque del manuscrito

**Marque el enfoque predominante:**
- [ ] Artículo de investigación empírica
- [ ] Estudio de caso
- [ ] Análisis comparativo
- [ ] Evaluación de intervención
- [x] Análisis metodológico
- [ ] Sistematización con sustento investigativo
- [ ] Revisión de literatura
- [ ] Otro: 

#### Mensaje científico central del artículo
El principal mensaje que deseo comunicar mediante este artículo es: **que es posible transformar microdatos censales masivos heredados en formato SPSS (`.sav`) en conocimiento científico auditable y reproducible en pocos segundos desde un único nodo, integrando herramientas modernas de sistemas y analítica columnar (Rust, Apache DataFusion, Parquet, DuckDB y Typst) sin depender de clústeres distribuidos ni flujos manuales opacos.**

#### Aporte esperado
Proveer una arquitectura de referencia abierta, contenerizada y replicable (`cenagro-cli` + almacén DuckDB + exportación determinista hacia figuras científicas), empíricamente evaluada sobre las `262,546` explotaciones agropecuarias del IV CENAGRO 2011 de Nicaragua y vinculada a un conjunto de datos abierto con DOI permanente en Zenodo.

---

### X. Fuentes científicas iniciales

1. Armbrust, M., Das, T., Sun, L., Yavuz, B., Zhu, S., & Murthy, M. (2020). Delta Lake: High-performance ACID table storage over cloud object stores. *Proceedings of the VLDB Endowment*, 13(12), 3411–3424. https://doi.org/10.14778/3415478.3415560
2. Armbrust, M., Ghodsi, A., Xin, R., & Zaharia, M. (2021). Lakehouse: A new generation of open platforms that unify data warehousing and advanced analytics. *Proceedings of the 11th Conference on Innovative Data Systems Research (CIDR 2021)*. https://www.cidrdb.org/cidr2021/papers/cidr2021_paper17.pdf
3. Boettiger, C. (2015). An introduction to Docker for reproducible research. *ACM SIGOPS Operating Systems Review*, 49(1), 71–79. https://doi.org/10.1145/2723872.2723882
4. Boucher, S. R., Barham, B. L., & Carter, M. R. (2005). The impact of “market-friendly” reforms on credit and land markets in Honduras and Nicaragua. *World Development*, 33(1), 107–128. https://doi.org/10.1016/j.worlddev.2004.09.004
5. Instituto Nacional de Información de Desarrollo (INIDE) & Ministerio Agropecuario y Forestal (MAGFOR). (2013). *IV Censo Nacional Agropecuario (IV CENAGRO): Aspectos metodológicos*. INIDE.
6. Lamb, A., Shen, Y., Heres, D., Chakraborty, J., Kabak, M. O., & Hsieh, L.-C. (2024). Apache Arrow DataFusion: A fast, embeddable, modular analytic query engine. *Companion of the 2024 International Conference on Management of Data (SIGMOD/PODS '24)*, 5–17. https://doi.org/10.1145/3626246.3653368
7. McSherry, F., Isard, M., & Murray, D. G. (2015). Scalability! But at what COST? *15th Workshop on Hot Topics in Operating Systems (HotOS XV)*. USENIX Association. https://www.usenix.org/conference/hotos15/workshop-program/presentation/mcsherry
8. Miranda Pérez, J. D. (2026). *Processed Dataset: CENAGRO 2011 (Nicaragua) - Agricultural Financing and Labor Impact* (Version 1.0.0) [Data set]. Zenodo. https://doi.org/10.5281/zenodo.20652059
9. Peng, R. D. (2011). Reproducible research in computational science. *Science*, 334(6060), 1226–1227. https://doi.org/10.1126/science.1213847
10. Raasveldt, M., & Mühleisen, H. (2019). DuckDB: An embeddable analytical database. *Proceedings of the 2019 International Conference on Management of Data (SIGMOD '19)*, 1981–1984. https://doi.org/10.1145/3299869.3320212

*(Nota: Todas las fuentes cuentan con verificación bibliográfica y DOI o enlace institucional. Al preparar el envío definitivo a Enfoque UTE, el formato de citas se ajustará al estilo IEEE exigido por la revista.)*

---

### XI. Revisión ética y de originalidad

| Pregunta de control | Sí | No | Debo revisar |
| :--- | :---: | :---: | :---: |
| ¿Las ideas provenientes de otros autores están citadas? | ☑ | ☐ | ☐ |
| ¿Las citas tienen su correspondiente referencia? | ☑ | ☐ | ☐ |
| ¿He evitado copiar fragmentos sin atribución? | ☑ | ☐ | ☐ |
| ¿Tengo derecho o autorización para utilizar los datos? | ☑ | ☐ | ☐ |
| ¿He considerado posibles acuerdos de autoría? | ☑ | ☐ | ☐ |
| ¿Revisé la originalidad del texto? | ☐ | ☐ | ☑ |
| ¿Analicé críticamente las coincidencias identificadas? | ☐ | ☐ | ☑ |

---

### XII. Autovaloración final

* **Fortaleza principal de mi propuesta:**  
  Cuenta con una implementación tecnológica real, contenerizada y verificada en ejecución (`cenagro-cli` + DuckDB + Typst), métricas reales reproducibles sobre `262,546` explotaciones agropecuarias y un conjunto de datos ya depositado con DOI en Zenodo.
* **Aspecto que necesito fortalecer:**  
  Diseñar un experimento comparativo controlado de rendimiento y consumo de memoria (por ejemplo, frente a un flujo tradicional en Python/pandas) si se desea incluir comparaciones de velocidad relativa, y definir el flujo de exportación limpia desde Typst hacia la plantilla oficial de la revista seleccionada (`.tex` o `.docx`).
* **Duda que deseo plantear durante el encuentro de acompañamiento:**  
  Para el envío a una revista como *Enfoque UTE* (que solicita plantilla oficial en LaTeX o Word y estilo IEEE) o *Revista Científica Estelí* (Word y APA 7.ª), ¿qué criterios recomiendan priorizar al decidir entre una revista regional de ingeniería en IEEE y una revista institucional multidisciplinaria en APA 7.ª cuando el trabajo parte de un proyecto integrador universitario?
