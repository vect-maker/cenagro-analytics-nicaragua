# Proyecto Integrador III: Data Analytics Ecosystem (CENAGRO 2011)

Este repositorio contiene una solución de ingeniería de datos integral para procesar, modelar y visualizar los resultados del **IV Censo Nacional Agropecuario de Nicaragua (CENAGRO 2011)**. El proyecto implementa una arquitectura de **Modern Data Stack** local, diseñada para maximizar la eficiencia computacional en hardware limitado.

## 🌐 Despliegue Público
La versión compilada de este informe se sirve estáticamente al público en la siguiente dirección:
**[cenagro-analytics-ni.netlify.app](https://cenagro-analytics-ni.netlify.app)**

## 🗄️ Dataset de Investigación (Open Access)
Los microdatos transformados, normalizados y anonimizados utilizados en esta investigación están disponibles públicamente para fines académicos y científicos.

* **DOI:** [10.5281/zenodo.20652059](https://zenodo.org/records/20652059)
* **Formato:** Parquet (Optimizado para lectura columnar/OLAP).
* **Licencia:** CC-BY 4.0 (Atribución Internacional).
* **Descripción:** Dataset resultante del pipeline ETL, que contiene los registros del CENAGRO 2011 tras el proceso de *downcasting*, tipificación estricta y desnormalización de tablas de hechos (Facts) y dimensiones (Dims).

> **Nota para investigadores:** Este dataset se distribuye en formato Parquet para garantizar la compatibilidad con motores analíticos modernos (DuckDB, Apache Arrow, Polars). Se recomienda consultar la documentación de la capa semántica en la sección de `/pages` para comprender el diccionario de variables y matrices de indicadores (One-Hot Encoding) aplicadas.

## 🚀 Capacidades del Sistema

*   **Procesamiento de Alto Rendimiento:** Motor ETL desarrollado en **Rust** utilizando **Apache DataFusion** para transformaciones vectorizadas y multihilo sobre memoria columnar **Arrow**.
*   **Arquitectura Desacoplada:** Separación estricta entre la ingesta (Python), transformación pesada (Rust), orquestación (Just), almacenamiento (DuckDB) y visualización (Evidence.dev).
*   **Análisis OLAP Eficiente:** Uso de **DuckDB** como motor analítico *in-process*, permitiendo consultas complejas sobre archivos Parquet con un consumo mínimo de memoria.
*   **Capa de Presentación como Código:** Portal de BI estático generado mediante **Evidence.dev**, donde los gráficos y métricas se definen mediante Markdown y SQL.
*   **Infraestructura Atómica:** Despliegue contenerizado mediante **Podman** (daemonless/rootless), garantizando la reproducibilidad del entorno sobre sistemas operativos inmutables como **Aurora Fedora**.

---

## 📂 Estructura del Repositorio

| Directorio | Propósito |
| :--- | :--- |
| `etl/` | CLI unificado en **Rust** (`cenagro-cli`) para descarga, ingesta `.sav` (`ambers`) y transformación (**DataFusion**). |
| `analytics/` | Portal de visualización en **Evidence.dev**, incluyendo el marco teórico y análisis descriptivos. |
| `paper/` | Manuscrito académico, resumen JUDC y diapositivas en **Typst**. |
| `infra/` | Definiciones de contenedores (**Containerfiles**) para Rust, Typst y el servidor de BI. |
| `mappings/` | Diccionarios maestros en CSV para la tipificación de variables geográficas y categóricas. |
| `sql/` | Scripts DDL/DML para la construcción del warehouse y carga de tablas en **DuckDB**. |

---

## Requisitos de Sistema

Este proyecto asume un entorno de desarrollo profesional en Linux (preferiblemente distribuciones basadas en **Fedora Aurora** o **Bazzite**) y requiere las siguientes herramientas instaladas para la ejecución, orquestación y edición del pipeline:

### Herramientas de Ejecución Obligatorias
*   **Podman**: Motor de contenedores *daemonless* y *rootless* utilizado para aislar el entorno de compilación de Rust y el servidor de BI.
*   **Just**: Orquestador de comandos (`justfile`) que automatiza el flujo de trabajo entre los diferentes componentes del sistema.
*   **DuckDB**: Motor analítico OLAP utilizado para la construcción del warehouse y la ejecución de consultas sobre archivos Parquet.

### Entorno de Desarrollo (IDE)
*   **Zellij**: Multiplexor de terminal utilizado para gestionar el layout del espacio de trabajo y las sesiones de consola concurrentes.
*   **Neovim (NVChad)**: Editor de texto principal configurado para el desarrollo en Rust y Markdown, integrado mediante el layout de desarrollo del proyecto.

> **Nota:** Se asume que estos binarios están presentes en el `$PATH` del sistema. La mayoría de los comandos definidos en el `justfile` fallarán si estas dependencias no están satisfechas.

---

## 🛠️ Guía de Ejecución y Flujo del Pipeline

El proyecto utiliza `just` para orquestar todas las fases del ciclo de vida del dato y los entornos contenerizados con **Podman**.

### Mapa de Comandos y Artefactos

```mermaid
flowchart TD
    C1["⚡ just etl download"] --> F1[("data/*.sav")]
    F1 --> C2["⚡ just etl ingest"]
    C2 --> F2[("data/*.parquet\n(Raw Staging)")]
    F2 --> C3["⚡ just etl transform"]
    C3 --> F3[("data/farms.parquet\n(Wide Table OLAP)")]
    F3 --> C4["⚡ just analytics build-warehouse"]
    M1[("mappings/*.csv\n(Dimensiones)")] --> C4
    C4 --> F4[("warehouse.duckdb")]
    F4 --> C5["⚡ just analytics add-meta"]
    C5 --> C6["⚡ just analytics run"]
    C6 --> APP["🌐 localhost:3000\n(Portal Evidence)"]
```

| Paso | Comando | Entrada (Input) | Salida (Output) |
| :---: | :--- | :--- | :--- |
| **1** | `just etl download` | Servidor INIDE (URL) | `data/*.sav` |
| **2** | `just etl ingest` | `data/*.sav` | `data/*.parquet` + `*-metadata.json` |
| **3** | `just etl transform` | `data/*.parquet` (explotaciones + parcelas) | `data/farms.parquet` |
| **4** | `just analytics build-warehouse` | `data/farms.parquet` + `mappings/*.csv` | `analytics/sources/warehouse/*.duckdb` |
| **5** | `just analytics add-meta` | `warehouse.duckdb` | Metadatos sincronizados |
| **6** | `just analytics run` | Almacén y metadatos | Servidor BI en `localhost:3000` |

---

### Fase 1: Configuración Inicial del Entorno (Setup Phase)

Ejecute `just setup` para inicializar todo el entorno automáticamente, o ejecute cada módulo por separado:

```bash
# Configuración completa (construye imágenes, instala dependencias BI/skills, clona referencias y descarga datos)
just setup

# O paso a paso por módulo:
just etl build-compiler           # Imagen compilador Rust (mold + clang)
just etl build                    # Imagen CLI cenagro-cli (perfil debug por defecto; use `build-prod` para release)
just analytics build-container    # Imagen del portal BI (Evidence.dev sobre Node.js 24 LTS)
just analytics setup              # Instala dependencias Node.js en analytics/
just paper build-container        # Imagen de compilación Typst
```

---

### Fase 2: Flujo de Datos y Ejecución (Data Pipeline Flow)

Una vez completada la fase de configuración, el flujo secuencial de datos se ejecuta mediante los módulos `etl`, `analytics` y `paper`:

#### 1. Descarga e Ingesta de Fuentes (`cenagro-cli` en Rust)
Descarga los microdatos oficiales desde los servidores del INIDE y convierte los archivos `.sav` a Parquet usando `ambers`:
```bash
# Descarga los archivos SPSS (.sav) originales en la carpeta data/
just etl download

# Convierte los archivos .sav a formato Parquet columnar y extrae los metadatos JSON
just etl ingest
```

#### 2. Procesamiento Vectorizado y Modelado (Rust + DataFusion)
Ejecuta el motor analítico compilado para aplicar limpieza de tipos, agrupaciones relacionales y feature engineering:
```bash
# Procesa y combina fincas con parcelas pre-agregadas, calculando ratios e indicadores
just etl transform
```
> **Salida:** Genera `data/farms.parquet`, una tabla de hechos denormalizada y optimizada para consultas analíticas.

#### 3. Carga del Data Warehouse (DuckDB)
Inicializa la base de datos analítica local, crea la tabla de hechos a partir del Parquet procesado y acopla los diccionarios dimensionales maestros:
```bash
# Crea warehouse.duckdb, carga dimensiones (mappings/) y define los Data Marts (vistas)
just analytics build-warehouse

# Sincroniza el catálogo de datos y metadatos con el portal de Evidence
just analytics add-meta
```

#### 4. Visualización y Análisis (Evidence.dev)
Asegúrese de haber ejecutado previamente `just analytics setup` para contar con las dependencias instaladas en `analytics/node_modules`. Luego, levante el portal interactivo de Business Intelligence para consultar las métricas e informes:
```bash
# Inicia el servidor de desarrollo local en http://localhost:3000 con recarga en vivo
just analytics run

# (Opcional) Compila el sitio estático para su despliegue público
just analytics build
```

---

## 📊 Capa Semántica y Métricas
El repositorio implementa métricas críticas para el análisis del sector agropecuario, tales como:
*   **Intensidad Laboral:** Factor de trabajo permanente y temporal absorbido por manzana de tierra.
*   **Matrices de Acceso a Crédito:** Mapeo detallado de fuentes de financiamiento y tasas de aprobación por rubro específico (Agrícola, Pecuario, Acuícola, Forestal).
*   **Aprovechamiento de Suelo:** Clasificación pre-agregada de uso de tierra en categorías anuales, permanentes, pastos y forestales.

---

## 👨‍💻 Desarrollo
Para iniciar un entorno de desarrollo integrado con **Zellij** y **Neovim** (NvChad) pre-configurado:
```bash
just enter
```
Este comando activa una sesión de terminal multiplexada con el editor, consola de bash y cliente SQL de **DuckDB** listos para operar.

---

## ⚖️ Licenciamiento Dual y Atribución

Este repositorio aplica un modelo de licenciamiento diferenciado para salvaguardar la autoría del software y la autoría colectiva del trabajo de investigación (ver detalles completos en [LICENSE](LICENSE)):

* **Pipeline ETL y Software:** Licencia **[MIT](LICENSE)** — Copyright (c) 2026 **José Daniel Miranda Pérez**.
* **Artículo Científico y Documentación:** Licencia **[Creative Commons CC-BY 4.0](LICENSE)** — Copyright (c) 2026 **Kendall Ezequiel Aguilar Rodríguez, José Daniel Miranda Pérez, Ricardo Alberto Oyarzo Morales, Luis David Medrano Dávila**.
* **Dataset Procesado:** Licencia **[CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/)** — Creado por **José Daniel Miranda Pérez** en Zenodo ([10.5281/zenodo.20652059](https://zenodo.org/records/20652059)).
* **Documentos Oficiales:** Publicaciones oficiales de INIDE, MAGFOR y GRUN conservadas para reproducibilidad científica bajo [Uso Justo y Descargo de Responsabilidad](paper/reference_documents/README.md).

---

## 📖 Cómo Citar / How to Cite

Si utiliza este trabajo en sus investigaciones, proyectos o desarrollo de software, por favor cite los componentes correspondientes:

### 1. Para citar el artículo científico (Todos los coautores):
```bibtex
@article{aguilar2026impacto,
  author  = {Aguilar Rodríguez, Kendall Ezequiel and Miranda Pérez, José Daniel and Oyarzo Morales, Ricardo Alberto and Medrano Dávila, Luis David},
  title   = {Impacto del Financiamiento en la Generación de Empleo y Diversificación Productiva de las Explotaciones Agropecuarias de Nicaragua (CENAGRO 2011)},
  year    = {2026},
  school  = {Universidad Nacional Autónoma de Nicaragua, Managua (UNAN-Managua)},
  note    = {Carrera de Ingeniería en Ciencias de Datos}
}
```

### 2. Para citar el pipeline de ingeniería y arquitectura computacional:
```bibtex
@software{miranda2026pipeline,
  author  = {Miranda Pérez, José Daniel},
  title   = {CENAGRO Analytics Pipeline: High-Performance Data Engineering and Modern Data Stack for Agricultural Census Microdata},
  year    = {2026},
  url     = {https://github.com/vect-maker/cenagro-analytics-nicaragua},
  version = {1.0.0}
}
```

### 3. Para citar el dataset procesado en Parquet (Zenodo):
```bibtex
@dataset{miranda2026dataset,
  author    = {Miranda Pérez, José Daniel},
  title     = {Processed Dataset: CENAGRO 2011 (Nicaragua) - Agricultural Financing and Labor Impact},
  year      = {2026},
  publisher = {Zenodo},
  version   = {1.0.0},
  doi       = {10.5281/zenodo.20652059},
  url       = {https://doi.org/10.5281/zenodo.20652059}
}
```
