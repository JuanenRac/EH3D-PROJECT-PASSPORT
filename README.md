<!-- =============================================================================
EH3D-PROJECT-PASSPORT
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_PROJECT_PASSPORT_BANNER.svg" alt="EH3D-PROJECT-PASSPORT banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-PROJECT-PASSPORT

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-PROJECT-PASSPORT: the technical passport of a project: tools, input and output files with their hashes, checks, limitations and pending decisions. Early code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-187-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line that read a passport (a JSON file whose sections are always written, even when empty), find bad hashes, unsafe paths, duplicates and tools without a version, print the SHA-256 of its canonical content, compare it with the files of a folder (which is only read) to find the ones that are missing or changed, compare two passports and print the references of files for writing one. All of it has run only on data made by its own tests. It also makes the passport of a `.eh3d` project of the suite (`from-project`: programs and versions, the content hash of each branch and what the reader of the project finds wrong) and tells which branches changed afterwards; the command line speaks eight languages. What does not exist: taking the manufacturing files or the parts of a board into the passport, the signature with a public key and the rebuilding of the manufacturing files. `from-project --history` and `--check` record the history of EH3D-DESIGN-HISTORY and the reports of checks by their hash and verdict. `from-project --profile` cites manufacturing profiles by name, version and hash, and the passport lists the software components and chips that the project states.

---

> **Safety and security status:** this repository is at its first steps and is not a safety system. Nothing written here replaces the limits, interlocks and emergency stop of the machine and its controller.

## 📋 At a glance

| | |
|---|---|
| Version | `0.1.2` |
| Maturity | Scaffolding |
| Tests | 187 |
| Stack | Rust, Python 3.10+ |
| On real hardware | Not run on hardware yet |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Repository Structure](#-repository-structure) · [Related Projects](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Repository checks | 🟡 | The repository check, the check of the pictures and the 68 tests of the base run in CI and pass. |
| Tests | 🟡 | 119 tests of the Rust code and the 68 of the base pass on a computer. They use only data made by the tests themselves, including a simulated project folder with seeded faults (a file missing, flipped, cut, grown or replaced by a folder) and its repair. |
| Real hardware | 🟠 | Not run on any machine or board: nothing here has been tried on hardware. |
| Planned function | 🟠 | Written: the sections of the passport, the checks, the canonical hash, the comparison with the files of a folder and between two passports, and the passport of a `.eh3d` project. Not written: the parts of a board taken from a project, the rebuilding of the manufacturing files and a signature with a public key. |
| Requirements | 🟠 | Of the 34 requirements, 28 are implemented and 6 are at prototype; none is validated, and the project files used in the tests were written by one program from its own example. |

## 🎯 Overview

* **What exists:** a library and a command line, without a window, that check a passport (`check`), compare it with a folder (`verify`), print its hash (`hash`), compare two passports (`compare`) and hash files (`hashfiles`). It also seals a passport with a key and checks the seal (`seal`, `verify-seal`): a keyed hash with a shared secret that shows the passport was not changed since it was sealed; it is optional, the key is never printed and a passport without a seal is as valid as before. `from-project --history` and `--check` record the history of EH3D-DESIGN-HISTORY and the reports of checks by their hash and verdict. **Planned:** the parts of a board in the passport, the rebuilding of the manufacturing files, the optional signature and a kind of server task.

## 🧩 Role in EH3D

EH3D-PROJECT-PASSPORT is part of the PHOENIX family of the EH3D Fabrication Suite. What it will do, what it will not do yet, its requirements and its relations with other repositories are written in the `docs/` folder.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-PROJECT-PASSPORT architecture: who uses it, what it holds and what it depends on" width="100%">
</p>

How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/project-passport-01-cli.png" alt="The command line writing file references, checking a passport and finding a file that changed" width="100%">
</p>

<p align="center"><em>The command line: `hashfiles` prints the references of the files for a passport, `check` finds nothing wrong in a good passport (exit code 0) and `verify` reports `PHOENIX-PASS-005` when a file no longer has the content the passport recorded (exit code 1).</em></p>

## 🚀 Quick start

You need Python 3.10 or newer for the checks and a Rust toolchain for the code. The repository EH3D-COMMON must be cloned beside this one: the shared crates are taken from it by path.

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

## 🧪 Testing

The code has 119 tests (`cargo test`) and the base has 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); all pass on a computer. The CI runs the repository check, the check of the pictures, the tests of the base and, for the Rust code, the format check, clippy with warnings as errors and the tests on Linux and Windows.

## 🏗️ Build & Release

The version lives in the `VERSION` file and in `eh3d.project.json`, and each version has its entry in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` builds the library and the `eh3d-project-passport` program; releases are published on GitHub.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-PROJECT-PASSPORT" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-PROJECT-PASSPORT/
├── docs/
│   ├── architecture.json structure.json         the data of the two pictures
│   ├── SCOPE.md REQUIREMENTS.md                 the scope, and the register of requirements with the test of each
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relations with other repositories and the threat model
│   ├── DECISIONS.md STATUS.md                   decisions that apply here and the honest status
│   ├── NOT_YET.md RULES.md                      ideas left for later and rules for writing code
│   ├── SUITE_FLOW.md                            one example project through five programs
│   └── adr/                                     the accepted decision records
├── AGENTS.md                                    rules for anyone who changes the repository
├── src/                                         the library and the command line
├── tests/                                       tests, among them requirements and the flow
├── Cargo.toml Cargo.lock deny.toml              Rust package and policy of the dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── tools/                                       the repository check, its tests and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and dashboard workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── VERSION                                      the version of the repository
├── CHANGELOG.md                                 what changed in each version
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* Early code: it has only run on data made by its own tests and on project files PHOENIX-CAD wrote from its own example; from a project it takes the programs and the branches (the history and the reports of checks come from files named with `--history` and `--check`), and it does not sign with a public key.

**Next**

* Wait until the contracts this project depends on are accepted (see `docs/DEPENDENCIES.md`), then write the first version with tests and replace the status rows with real results.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): the map of the suite, its architecture, the conventions and the shared checks
* Planned relations, not built yet (EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-MANUFACTURING-PROFILE, EH3D-COMPONENT-INTELLIGENCE, EH3D-LAB-BRIDGE): see [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentation

* [The conventions of the suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Flow between the programs](docs/SUITE_FLOW.md): one example project through five programs of the suite, step by step.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.

## 🤝 Contributing & Community

* Before a pull request run `python -I tools/ci_validate.py` and the tests of the base: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
