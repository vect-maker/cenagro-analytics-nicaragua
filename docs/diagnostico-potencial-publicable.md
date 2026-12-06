# UNIVERSIDAD NACIONAL AUTÓNOMA DE NICARAGUA, MANAGUA
**UNAN - MANAGUA**

## CURSO DE REDACCIÓN Y PUBLICACIÓN DE ARTÍCULO CIENTÍFICO
**Unidad I. Fundamentos de la publicación científica**  
**Actividad 2.1 Diagnóstico de potencial publicable del artículo científico**  
*Diagnóstico completado a partir del proyecto de investigación CENAGRO 2011 (`paper/main.typ`) y las guías en `docs/references/`*

---

### 1. Presentación

Documento diagnóstico correspondiente a la **Actividad 2.1**, elaborado sobre la investigación concluida *"Impacto del Financiamiento en el Empleo y la Diversificación Productiva de Explotaciones Agropecuarias Nicaragüenses"*, desarrollada en la carrera de Ingeniería en Ciencias de Datos (UNAN-Managua).

---

### 2. Competencia de la unidad

Diagnostica el potencial publicable de una investigación, tesis, proyecto o experiencia académica mediante la delimitación temática, identificación del problema, argumentación de su relevancia científica, exploración de revistas pertinentes y definición preliminar del enfoque del manuscrito, aplicando principios de integridad académica y uso responsable de fuentes.

---

### 3. Ruta de aprendizaje

#### Momento 1. Reconozca su punto de partida

**Matriz de preselección**

| Posible investigación o experiencia | Estado | Resultados disponibles | Relevancia actual | Posibilidad inicial de artículo |
| :--- | :--- | :--- | :--- | :--- |
| **Opción 1:** Impacto del financiamiento en el empleo y la diversificación productiva (CENAGRO 2011) | Concluida (monografía `docs/main.pdf`, resumen JUDC, presentación y dataset en Zenodo) | Análisis censal completo (`262,546` registros en `227,541` fincas): embudo crediticio, intensidad/estabilidad laboral y uso del suelo | Alta (insumo directo para políticas de crédito rural, formalización laboral y reconversión productiva) | **Alta** (resultados empíricos inéditos a escala censal y pipeline 100% reproducible) |
| **Opción 2:** Arquitectura Modern Data Stack (Rust + DataFusion + DuckDB + Evidence.dev) para microdatos censales | Concluida (implementada en `etl/`, `sql/` y `analytics/`) | Benchmark de procesamiento (`~7.4s`), warehouse OLAP y portal BI público | Media-Alta (pertinente como artículo metodológico/tecnológico) | **Media** (mejor aprovechable como soporte metodológico o artículo secundario) |
| **Opción 3:** Sistematización de integración curricular en Ciencia de Datos (CITG013) | Concluida (Capítulo IV de `paper/main.typ`) | Matriz de articulación de 6 asignaturas | Media (ámbito estrictamente docente-curricular) | **Baja** (menor alcance científico disciplinar) |

**Opción seleccionada:** **Opción 1** — *Impacto del financiamiento en el empleo y la diversificación productiva de explotaciones agropecuarias nicaragüenses a partir de microdatos del IV CENAGRO 2011*.

---

#### Momento 2. Analice el potencial publicable

**Sobre la base investigativa**
* **¿Problema claramente identificado?** Sí: dilucidar si la restricción crediticia rural proviene del rechazo bancario o de la autoexclusión de entrada, y si el crédito genera empleo estable y diversificación productiva.
* **¿Datos y evidencias suficientes?** Sí: universo censal completo (`227,541` explotaciones / `262,546` registros productivos) procesado sin muestreo y respaldado por 6 figuras cuantitativas derivadas de DuckDB.
* **¿Aportan información relevante?** Sí: cuantifican la brecha real de solicitud (`15.9%`) frente a aprobación (`92.6%`), el incremento en intensidad laboral (`+171.6%` en medianas/grandes y `+33.3%` en pequeñas), la persistencia de temporalidad (`68.6%`) y el aumento en cultivos permanentes (`+9.3` p.p.).
* **¿Vigencia e interés académico?** Sí: dialoga directamente con la literatura de racionamiento de crédito, mercados laborales rurales y resiliencia agraria en Centroamérica.
* **¿Qué aporta el estudio?** Evidencia empírica censal controlada por tamaño de finca, acompañada de replicabilidad computacional abierta.

**Sobre las condiciones del manuscrito**
* **¿Mensaje científico central identificable?** Sí: el principal cuello de botella del crédito rural en Nicaragua es la autoexclusión/barrera de entrada (no el rechazo en ventanilla), y aunque el crédito multiplica el empleo y la diversificación hacia cultivos permanentes, financia principalmente mano de obra estacional.
* **¿Posible delimitar a un aspecto específico?** Sí: centrar el artículo en los efectos microeconómicos del financiamiento sobre empleo y uso del suelo, manteniendo la arquitectura tecnológica resumida en la sección metodológica.
* **¿Literatura científica disponible?** Sí (`@stiglitz1981`, `@boucher2005`, `@boucher2008`, `@boserup1965`, `@feder1990`, `@seven2020`, `@lin2011`, además de fuentes oficiales `@cenagro2013`, `@grun2021`, `@nicaragua2007ley640`).
* **¿Uso ético y legal de datos?** Sí: microdatos censales públicos oficiales del INIDE/MAGFOR y conjunto derivado publicado en Zenodo bajo DOI `10.5281/zenodo.20652059` (`@miranda2026dataset`).
* **¿Autoría responsable?** Sí: cuatro coautores estudiantes de Ingeniería en Ciencias de Datos (José Daniel Miranda Pérez, Kendall Ezequiel Aguilar Rodríguez, Ricardo Alberto Oyarzo Morales y Luis David Medrano Dávila) y tutor académico (MSc. Deyvi Antonio López Rojas), todos identificados con ORCID.

---

#### Momento 3. Delimite la propuesta de artículo

* **Investigación de origen:** Trabajo de investigación derivado de producto integrador de componentes curriculares (*Impacto del Financiamiento en el Empleo y la Diversificación Productiva de Explotaciones Agropecuarias Nicaragüenses*, UNAN-Managua, 2026).
* **Tema amplio:** Financiamiento agropecuario, empleo rural y transformación productiva en economías en desarrollo.
* **Aspecto específico que se comunicará:** Contraste empírico entre explotaciones agropecuarias financiadas y no financiadas —controlado por tamaño de finca— en tres dimensiones: embudo de acceso al crédito, densidad y estabilidad laboral, y diversificación hacia cultivos permanentes.
* **Unidad de análisis o población:** Explotaciones Agropecuarias (EA) empadronadas en el IV CENAGRO (`227,541` fincas / `262,546` registros productivos analíticos).
* **Contexto territorial o institucional:** República de Nicaragua (`153` municipios en `17` departamentos/regiones), con datos levantados por INIDE y MAGFOR.
* **Período, si es pertinente:** Ciclo agrícola `2010–2011` (IV Censo Nacional Agropecuario, CENAGRO 2011).
* **Tema delimitado del artículo:** *Acceso al financiamiento, absorción laboral y diversificación productiva en las explotaciones agropecuarias de Nicaragua: evidencia censal a partir del IV CENAGRO 2011*.

---

#### Momento 4. Identifique el problema científico del manuscrito

Los análisis empíricos previos sobre el crédito agropecuario en Nicaragua se han sustentado mayoritariamente en encuestas muestrales acotadas o agregados departamentales, dejando sin resolver si la baja cobertura financiera responde a rechazo bancario en ventanilla o a autoexclusión previa, y si el financiamiento genera empleo permanente o únicamente estacional. Aunque la teoría económica documenta el racionamiento por riesgo y la intensificación agraria bajo presión sobre la tierra, persiste una brecha empírica a escala censal completa. Esta investigación procesa el universo íntegro del IV CENAGRO 2011 (`262,546` registros productivos en `227,541` explotaciones) mediante un pipeline reproducible en Rust y DuckDB, aportando evidencia cuantitativa controlada por tamaño de finca sobre el embudo crediticio (`15.9%` de postulación y `92.6%` de aprobación), la densidad laboral (`+171.6%` en medianas/grandes, `68.6%` exclusivamente temporal) y la transición hacia cultivos permanentes (`+9.3` puntos porcentuales).

---

#### Momento 5. Argumente la relevancia científica

La relevancia científica del estudio radica en superar el sesgo de agregación muestral mediante el procesamiento determinista del censo agropecuario completo de Nicaragua, permitiendo contrastar simultáneamente las teorías de racionamiento de crédito por riesgo, absorción laboral y transición productiva tipo Boserup sobre microdatos reales. Académicamente, resulta pertinente porque articula ingeniería de datos de alto rendimiento (Rust, Apache DataFusion, DuckDB) con economía agraria aplicada, ofreciendo un flujo abierto y verificable con código versionado y conjunto de datos publicado bajo DOI en Zenodo. El problema mantiene plena vigencia en la agenda de desarrollo rural y seguridad alimentaria (Plan Nacional de Lucha contra la Pobreza 2022–2026), dado que las brechas de garantías hipotecarias, la estacionalidad del empleo agrícola y la baja productividad de la ganadería extensiva continúan limitando el crecimiento del sector. Los resultados aportan evidencia cuantitativa directa para el diseño de garantías recíprocas no colaterales, incentivos a la formalización contractual y líneas de crédito orientadas a cultivos perennes. De este conocimiento se benefician investigadores agrarios, instituciones rectoras de política pública (INIDE, MAG, Banco Produzcamos), cooperativas financieras y productores rurales.

---

#### Momento 6. Formule el objetivo general

> *Evaluar el impacto del financiamiento en la generación de empleo y la diversificación productiva de las explotaciones agropecuarias de Nicaragua a partir de los datos del CENAGRO 2011.*

*(Correspondencia verificada: la brecha de exclusión crediticia y los efectos diferenciados sobre empleo y uso del suelo → objetivo general → 6 figuras empíricas censales → artículo empírico-analítico.)*

---

#### Momento 7. Explore posibles revistas científicas

| Criterio | Revista 1 | Revista 2 | Revista 3 |
| :--- | :--- | :--- | :--- |
| **Nombre** | *La Calera* | *Agronomía Mesoamericana* | *Revista Científica Estelí* (FAREM-Estelí, UNAN-Managua) |
| **Área temática** | Ciencias agropecuarias, forestales, ambientales y recursos naturales | Ciencias agronómicas, desarrollo rural y sistemas agropecuarios mesoamericanos | Multidisciplinaria (tecnología, medio ambiente, desarrollo humano y ciencias sociales) |
| **Alcance** | Nacional (Nicaragua) y regional (Centroamérica) | Regional (Mesoamérica) e internacional | Nacional y latinoamericano |
| **Tipo de artículos** | Artículos científicos originales, notas técnicas y revisiones | Artículos científicos originales, notas técnicas y revisiones | Artículos científicos, ensayos y sistematizaciones |
| **Indexación o directorios** | Latindex Catálogo 2.0, DOAJ, CAMJOL, Dialnet, BIBLAT, REDIB, Crossref | Scopus, SciELO, Web of Science (ESCI), Redalyc, DOAJ, Latindex | Latindex Catálogo 2.0, CAMJOL, DOAJ, Dialnet, Portal UNAN-Managua |
| **Idioma** | Español | Español (e inglés) | Español |
| **Frecuencia** | Semestral | Cuatrimestral | Trimestral |
| **Normas para autores revisadas** | Pendiente de revisión detallada antes del envío | Pendiente de revisión detallada antes del envío | Pendiente de revisión detallada antes del envío |
| **Pertinencia temática** | **Alta** | **Alta** | **Media-Alta** |

**Selección preliminar y justificación:** Se selecciona preliminarmente ***La Calera*** (Universidad Nacional Agraria, UNA, Nicaragua) como primera opción de envío nacional/regional (con *Agronomía Mesoamericana* como alternativa de mayor alcance internacional en Scopus/SciELO). *La Calera* tiene pertinencia directa con el sector agropecuario nicaragüense, publica en español en acceso abierto diamante con DOI (Crossref) e indexación en DOAJ/Latindex 2.0/CAMJOL, y atiende exactamente a la comunidad de investigadores, agrónomos y planificadores rurales interesada en los hallazgos del CENAGRO 2011.

---

#### Momento 8. Defina el enfoque inicial del manuscrito

* **Enfoque preliminar:** Presentación de resultados empíricos con análisis explicativo-comparativo (contraste transversal controlado por estrato de tamaño de explotación).
* **Mensaje científico central:** En el agro nicaragüense, la principal restricción financiera no es el rechazo bancario en ventanilla (`92.6%` de aprobación), sino la exclusión previa de acceso (`84.1%` no solicita crédito); cuando las fincas acceden a financiamiento, duplican su intensidad laboral y migran hacia cultivos permanentes y mayor diversificación, aunque el empleo generado sigue siendo mayoritariamente temporal (`68.6%`).
* **Principal aporte esperado:** Proveer la primera radiografía censal completa y reproducible (`262,546` registros) que desagrega el embudo crediticio, la dualidad empleo-temporalidad y la ruptura de la extensificación ganadera en Nicaragua, junto con código y datos abiertos reutilizables.

---

#### Momento 9. Revise el uso responsable de fuentes

* **Estado verificado en `paper/references.bib` y `paper/main.typ`:**
  * Todas las referencias (`11` entradas) fueron auditadas mediante `bib_lint.py` (`0` errores, `0` advertencias), Crossref API, Zenodo API y cotejo directo con los PDFs oficiales locales en `paper/reference_documents/`.
  * Se corrigieron dos citas descontextualizadas de `@cenagro2013` en la introducción y estado del arte, sustituyéndolas por `@boucher2005` y `@nicaragua2007ley640`, y se incorporaron `@feder1990`, `@seven2020` y `@lin2011` para respaldar las secciones de empleo rural y diversificación productiva.
  * El manuscrito utiliza estilo **APA 7.ª edición** en Typst (`#bibliography("references.bib", style: "apa")`), alineado con [docs/references/guia-normas-apa-7a-edicion.md](references/guia-normas-apa-7a-edicion.md); además, el archivo `.bib` puede importarse directamente en **Zotero** ([docs/references/tutorial-completo-zotero.md](references/tutorial-completo-zotero.md)) o **Mendeley** ([docs/references/tutorial-completo-mendeley.md](references/tutorial-completo-mendeley.md)) si la revista exige envío en Word/Google Docs.
  * **Pendiente menor:** Agregar referencia formal para la mención a Amartya Sen / PNUD en la justificación (`paper/main.typ`, línea 204).

---

#### Momento 10. Revise y entregue

1. **Título preliminar:** *Acceso al financiamiento, absorción laboral y diversificación productiva en las explotaciones agropecuarias de Nicaragua: evidencia censal a partir del IV CENAGRO 2011*.
2. **Nivel de avance:** Monografía base completa y compilada (`docs/main.pdf`), resumen JUDC (`docs/abstract.pdf`), presentación (`docs/slides.pdf`), pipeline reproducible (`cenagro-cli` + DuckDB) y dataset depositado en Zenodo (`10.5281/zenodo.20652059`).
3. **Siguiente paso:** Transformar la monografía base en artículo científico bajo arquitectura IMRyD (según [docs/references/fundamentos-publicacion-cientifica.md](references/fundamentos-publicacion-cientifica.md), §6.1 y §6.3), resumiendo los capítulos curriculares y de ingeniería en una sección concisa de *Materiales y Métodos*, ajustando el formato a *La Calera* / APA 7.ª edición y guardando el entregable final como `Producto1_SuNombre`.

---

### 7. Producto esperado (Lista de verificación)

1. **Identificación de la investigación base:** Completado (Momento 1 y 3).
2. **Nivel de avance:** Concluida en formato monografía + plataforma reproducible.
3. **Título preliminar:** Definido (Momento 10).
4. **Delimitación temática:** Completado (Momento 3).
5. **Identificación del problema:** Completado (`~136` palabras, Momento 4).
6. **Justificación preliminar de relevancia científica:** Completado (`~183` palabras, Momento 5).
7. **Objetivo general:** Formulado (Momento 6).
8. **Exploración de revistas afines:** Completado con 3 revistas reales verificadas (Momento 7).
9. **Selección preliminar de una revista:** *La Calera* (UNA, Nicaragua) (Momento 7).
10. **Definición inicial del enfoque del manuscrito:** Empírico-explicativo comparativo (Momento 8).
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
