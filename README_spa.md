<!-- =============================================================================
EH3D-PROJECT-PASSPORT
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_PROJECT_PASSPORT_BANNER.svg" alt="EH3D-PROJECT-PASSPORT banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-PROJECT-PASSPORT

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-PROJECT-PASSPORT: el pasaporte técnico de un proyecto: herramientas, archivos de entrada y de salida con sus hashes, comprobaciones, limitaciones y decisiones pendientes. Código inicial.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-182-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que se ejecuta hoy:** una biblioteca de Rust y una línea de comandos que leen un pasaporte (un archivo JSON cuyas secciones se escriben siempre, aunque estén vacías), encuentran hashes incorrectos, rutas inseguras, duplicados y herramientas sin versión, muestran el SHA-256 de su contenido canónico, lo comparan con los archivos de una carpeta (que solo se lee) para hallar los que faltan o han cambiado, comparan dos pasaportes y muestran las referencias de archivos para escribir uno. Todo se ha ejecutado solo con datos hechos por sus propias pruebas. También hace el pasaporte de un proyecto `.eh3d` de la suite (`from-project`: programas y versiones, el hash de contenido de cada rama y lo que el lector del proyecto encuentra mal) e indica qué ramas cambiaron después; la línea de comandos habla ocho idiomas. Lo que no existe: llevar al pasaporte los archivos de fabricación o las piezas de una placa, la firma con clave pública y la reconstrucción de los archivos de fabricación. `from-project --history` y `--check` registran el historial de EH3D-DESIGN-HISTORY y los informes de las comprobaciones por su hash y su veredicto. `from-project --profile` cita perfiles de fabricación por nombre, versión y hash, y el pasaporte lista los componentes de software y los chips que declara el proyecto.

---

> **Estado de seguridad (safety) y de seguridad informática:** este repositorio está en sus primeros pasos y no es un sistema de seguridad (safety). Nada de lo escrito aquí sustituye los límites, los enclavamientos y la parada de emergencia de la máquina y de su controlador.

## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.1.1` |
| Madurez | Andamiaje |
| Pruebas | 182 |
| Pila tecnológica | Rust, Python 3.10+ |
| En hardware real | Aún no se ha ejecutado en hardware |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura del repositorio](#-estructura-del-repositorio) · [Proyectos relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Comprobaciones del repositorio | 🟡 | La comprobación del repositorio, la de las imágenes y las 68 pruebas de la base se ejecutan en el CI y pasan. |
| Pruebas | 🟡 | Las 116 pruebas del código Rust y las 68 de la base pasan en un ordenador. Usan solo datos hechos por las propias pruebas, incluida una carpeta de proyecto simulada con fallos de semilla fija (un archivo ausente, alterado, cortado, ampliado o sustituido por una carpeta) y su reparación. |
| Hardware real | 🟠 | No se ha ejecutado en ninguna máquina ni placa: nada de aquí se ha probado en hardware. |
| Función planificada | 🟠 | Escrito: las secciones del pasaporte, las comprobaciones, el hash canónico, la comparación con los archivos de una carpeta y entre dos pasaportes, y el pasaporte de un proyecto `.eh3d`. Sin escribir: las piezas de una placa tomadas de un proyecto, la reconstrucción de los archivos de fabricación y una firma con clave pública. |
| Requisitos | 🟠 | De los 34 requisitos, 28 están implementados y 6 en prototipo; ninguno está validado y los archivos de proyecto de las pruebas los escribió un solo programa a partir de su propio ejemplo. |

## 🎯 Resumen

* **Lo que existe:** una biblioteca y una línea de comandos, sin ventana, que comprueban un pasaporte (`check`), lo comparan con una carpeta (`verify`), muestran su hash (`hash`), comparan dos pasaportes (`compare`) y calculan el hash de archivos (`hashfiles`). También sella un pasaporte con una clave y comprueba el sello (`seal`, `verify-seal`): un hash con clave y secreto compartido que muestra que el pasaporte no cambió desde que se selló; es opcional, la clave nunca se imprime y un pasaporte sin sello es tan válido como antes. `from-project --history` y `--check` registran el historial de EH3D-DESIGN-HISTORY y los informes de las comprobaciones por su hash y su veredicto. **Planificado:** las piezas de una placa en el pasaporte, la reconstrucción de los archivos de fabricación, la firma opcional y un tipo de tarea del servidor.

## 🧩 Papel en EH3D

EH3D-PROJECT-PASSPORT forma parte de la familia PHOENIX de la EH3D Fabrication Suite. Lo que hará, lo que todavía no hará, sus requisitos y sus relaciones con otros repositorios están escritos en la carpeta `docs/`.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-PROJECT-PASSPORT: quién lo usa, qué contiene y de qué depende" width="100%">
</p>

Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba contra el código.

## 🖼️ Capturas de pantalla

<p align="center">
  <img src="images/screens/project-passport-01-cli.png" alt="La línea de órdenes escribiendo referencias de archivos, comprobando un pasaporte y encontrando un archivo que cambió" width="100%">
</p>

<p align="center"><em>La línea de órdenes: `hashfiles` muestra las referencias de los archivos para un pasaporte, `check` no encuentra nada mal en un pasaporte correcto (código de salida 0) y `verify` informa de `PHOENIX-PASS-005` cuando un archivo ya no tiene el contenido que registró el pasaporte (código de salida 1).</em></p>

## 🚀 Inicio rápido

Necesitas Python 3.10 o superior para las comprobaciones y una cadena de herramientas de Rust para el código. El repositorio EH3D-COMMON debe estar clonado junto a este: las bibliotecas compartidas se toman de él por ruta.

```bash
cargo build --release
cargo test
cargo run -- check <passport.json>
cargo run -- from-project <folder> <project.eh3d> --out passport.json
cargo run -- from-project <folder> <project.eh3d> --history <history.json> --check <name>=<report.json> --out passport.json
cargo run -- verify passport.json <folder> --lang en
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Pruebas

El código tiene 116 pruebas (`cargo test`) y la base tiene 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); todas pasan en un ordenador. El CI ejecuta la comprobación del repositorio, la de las imágenes, las pruebas de la base y, para el código Rust, la comprobación de formato, clippy con las advertencias como errores y las pruebas en Linux y Windows.

## 🏗️ Compilación y publicación

La versión vive en el archivo `VERSION` y en `eh3d.project.json`, y cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la biblioteca y el programa `eh3d-project-passport`; las versiones se publican en GitHub.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-PROJECT-PASSPORT" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-PROJECT-PASSPORT/
├── docs/
│   ├── architecture.json structure.json         los datos de las dos imágenes
│   ├── SCOPE.md REQUIREMENTS.md                 el alcance y el registro de requisitos con la prueba de cada uno
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relaciones con otros repositorios y modelo de amenazas
│   ├── DECISIONS.md STATUS.md                   decisiones que se aplican aquí y estado honesto
│   ├── NOT_YET.md RULES.md                      ideas para más adelante y reglas para escribir código
│   ├── SUITE_FLOW.md                            un proyecto de ejemplo a través de cinco programas
│   └── adr/                                     los registros de decisiones aceptadas
├── AGENTS.md                                    reglas para quien cambia el repositorio
├── src/                                         la biblioteca y la línea de comandos
├── tests/                                       pruebas, entre ellas requisitos y flujo
├── Cargo.toml Cargo.lock deny.toml              paquete de Rust y política de dependencias
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── tools/                                       la comprobación del repositorio, sus pruebas y las herramientas de las imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y del panel, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── VERSION                                      la versión del repositorio
├── CHANGELOG.md                                 qué cambió en cada versión
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* Código inicial: solo se ha ejecutado con datos de sus propias pruebas y con archivos de proyecto que PHOENIX-CAD escribió desde su propio ejemplo; de un proyecto toma los programas y las ramas (el historial y los informes de las comprobaciones vienen de archivos indicados con `--history` y `--check`), y no firma con clave pública.

**Siguiente**

* Esperar a que se acepten los contratos de los que depende este proyecto (véase `docs/DEPENDENCIES.md`), escribir después la primera versión con pruebas y sustituir las filas de estado por resultados reales.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): el mapa de la suite, su arquitectura, las convenciones y las comprobaciones compartidas
* Relaciones planificadas, aún sin construir (EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-MANUFACTURING-PROFILE, EH3D-COMPONENT-INTELLIGENCE, EH3D-LAB-BRIDGE): véase [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentación

* [Las convenciones de la suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Flujo entre los programas](docs/SUITE_FLOW.md): un proyecto de ejemplo a través de cinco programas de la suite, paso a paso.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecuta `python -I tools/ci_validate.py` y las pruebas de la base: todo debe pasar. Consulta [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio en el texto se hace en los ocho archivos, y las dos imágenes se dibujan a partir de `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informa de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
