<!-- =============================================================================
EH3D-PROJECT-PASSPORT
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_PROJECT_PASSPORT_BANNER.svg" alt="EH3D-PROJECT-PASSPORT banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-PROJECT-PASSPORT

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-PROJECT-PASSPORT: der technische Pass eines Projekts: Werkzeuge, Ein- und Ausgabedateien mit ihren Hashes, Prüfungen, Einschränkungen und offene Entscheidungen. Früher Code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-187-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.2-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute tatsächlich läuft:** eine Rust-Bibliothek und eine Befehlszeile, die einen Pass lesen (eine JSON-Datei, deren Abschnitte immer geschrieben werden, auch wenn sie leer sind), fehlerhafte Hashes, unsichere Pfade, Duplikate und Werkzeuge ohne Version finden, den SHA-256 seines kanonischen Inhalts ausgeben, ihn mit den Dateien eines Ordners (der nur gelesen wird) vergleichen, um fehlende oder geänderte zu finden, zwei Pässe vergleichen und die Verweise von Dateien zum Schreiben eines Passes ausgeben. Alles lief nur mit Daten, die die eigenen Tests erzeugen. Außerdem erstellt sie den Pass eines `.eh3d`-Projekts der Suite (`from-project`: Programme und Versionen, der Inhaltshash jedes Zweigs und was der Projektleser als fehlerhaft findet) und meldet, welche Zweige sich danach geändert haben; die Befehlszeile spricht acht Sprachen. Es fehlen: die Übernahme von Fertigungsdateien oder der Bauteile einer Platine in den Pass, die Signatur mit öffentlichem Schlüssel und der Neuaufbau der Fertigungsdateien. `from-project --history` und `--check` halten die Historie von EH3D-DESIGN-HISTORY und die Prüfberichte mit Hash und Urteil fest. `from-project --profile` zitiert Fertigungsprofile mit Name, Version und Hash, und der Pass listet die Softwarekomponenten und Chips auf, die das Projekt angibt.

---

> **Stand von Sicherheit und IT-Sicherheit:** dieses Repository steht am Anfang und ist kein Sicherheitssystem (Safety). Nichts hier Geschriebenes ersetzt die Grenzen, Verriegelungen und den Not-Aus der Maschine und ihrer Steuerung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.1.2` |
| Reifegrad | Gerüst |
| Tests | 187 |
| Technologie-Stack | Rust, Python 3.10+ |
| Auf echter Hardware | Noch nicht auf Hardware ausgeführt |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur des Repositorys](#-struktur-des-repositorys) · [Verwandte Projekte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Repository-Prüfungen | 🟡 | Die Repository-Prüfung, die Prüfung der Bilder und die 68 Tests der Basis laufen in der CI und bestehen. |
| Tests | 🟡 | Die 119 Tests des Rust-Codes und die 68 der Basis bestehen auf einem Rechner. Sie verwenden nur Daten, die die Tests selbst erzeugen, darunter ein simulierter Projektordner mit festen Zufallsfehlern (eine Datei fehlt, ist verändert, gekürzt, verlängert oder durch einen Ordner ersetzt) und seine Reparatur. |
| Echte Hardware | 🟠 | Auf keiner Maschine und keiner Platine ausgeführt: nichts hier wurde auf Hardware ausprobiert. |
| Geplante Funktion | 🟠 | Geschrieben: die Abschnitte des Passes, die Prüfungen, der kanonische Hash, der Vergleich mit den Dateien eines Ordners und zwischen zwei Pässen sowie der Pass eines `.eh3d`-Projekts. Nicht geschrieben: die Bauteile einer Platine aus einem Projekt, der Neuaufbau der Fertigungsdateien und eine Signatur mit öffentlichem Schlüssel. |
| Anforderungen | 🟠 | Von den 34 Anforderungen sind 28 umgesetzt und 6 im Prototyp; keine ist validiert, und die Projektdateien der Tests hat ein einziges Programm aus seinem eigenen Beispiel geschrieben. |

## 🎯 Überblick

* **Was es gibt:** eine Bibliothek und eine Befehlszeile ohne Fenster, die einen Pass prüfen (`check`), mit einem Ordner vergleichen (`verify`), seinen Hash ausgeben (`hash`), zwei Pässe vergleichen (`compare`) und Dateien hashen (`hashfiles`). Es versiegelt auch einen Pass mit einem Schlüssel und prüft das Siegel (`seal`, `verify-seal`): ein Hash mit gemeinsamem Geheimnis, der zeigt, dass der Pass seit dem Versiegeln nicht geändert wurde; es ist optional, der Schlüssel wird nie ausgegeben, und ein Pass ohne Siegel ist so gültig wie zuvor. `from-project --history` und `--check` halten die Historie von EH3D-DESIGN-HISTORY und die Prüfberichte mit Hash und Urteil fest. **Geplant:** die Bauteile einer Platine im Pass, der Neuaufbau der Fertigungsdateien, die optionale Signatur und eine Art Serveraufgabe.

## 🧩 Rolle in EH3D

EH3D-PROJECT-PASSPORT gehört zur PHOENIX-Familie der EH3D Fabrication Suite. Was es tun wird, was es noch nicht tun wird, seine Anforderungen und seine Beziehungen zu anderen Repositories stehen im Ordner `docs/`.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-PROJECT-PASSPORT: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>

Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/project-passport-01-cli.png" alt="Die Befehlszeile schreibt Dateiverweise, prüft einen Pass und findet eine geänderte Datei" width="100%">
</p>

<p align="center"><em>Die Befehlszeile: `hashfiles` gibt die Verweise der Dateien für einen Pass aus, `check` findet an einem guten Pass nichts Falsches (Exit-Code 0) und `verify` meldet `PHOENIX-PASS-005`, wenn eine Datei nicht mehr den Inhalt hat, den der Pass festgehalten hat (Exit-Code 1).</em></p>

## 🚀 Schnellstart

Für die Prüfungen brauchst du Python 3.10 oder neuer, für den Code eine Rust-Toolchain. Das Repository EH3D-COMMON muss neben diesem geklont sein: die gemeinsamen Crates werden von dort über den Pfad bezogen.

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

## 🧪 Tests

Der Code hat 119 Tests (`cargo test`), die Basis hat 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); alle bestehen auf einem Rechner. Die CI führt die Repository-Prüfung, die Prüfung der Bilder, die Tests der Basis und für den Rust-Code die Formatprüfung, clippy mit Warnungen als Fehlern und die Tests unter Linux und Windows aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in der Datei `VERSION` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` baut die Bibliothek und das Programm `eh3d-project-passport`; Releases werden auf GitHub veröffentlicht.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-PROJECT-PASSPORT" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-PROJECT-PASSPORT/
├── docs/
│   ├── architecture.json structure.json         die Daten der beiden Bilder
│   ├── SCOPE.md REQUIREMENTS.md                 der Umfang und das Anforderungsregister mit dem Test jeder Anforderung
│   ├── DEPENDENCIES.md THREAT_MODEL.md          Beziehungen zu anderen Repositories und Bedrohungsmodell
│   ├── DECISIONS.md STATUS.md                   hier geltende Entscheidungen und ehrlicher Status
│   ├── NOT_YET.md RULES.md                      Ideen für später und Regeln zum Schreiben von Code
│   ├── SUITE_FLOW.md                            ein Beispielprojekt durch fünf Programme
│   └── adr/                                     die angenommenen Entscheidungsprotokolle
├── AGENTS.md                                    Regeln für alle, die das Repository ändern
├── src/                                         die Bibliothek und die Befehlszeile
├── tests/                                       Tests, auch für Anforderungen und Ablauf
├── Cargo.toml Cargo.lock deny.toml              Rust-Paket und Richtlinie der Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── tools/                                       die Repository-Prüfung, ihre Tests und die Bild-Werkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Dashboard-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── VERSION                                      die Version des Repositorys
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Früher Code: nur mit Daten der eigenen Tests und mit Projektdateien ausgeführt, die PHOENIX-CAD aus seinem eigenen Beispiel geschrieben hat; aus einem Projekt übernimmt er Programme und Zweige (Historie und Prüfberichte stammen aus mit `--history` und `--check` genannten Dateien), und er signiert nicht mit öffentlichem Schlüssel.

**Als Nächstes**

* Warten, bis die Verträge, von denen dieses Projekt abhängt, akzeptiert sind (siehe `docs/DEPENDENCIES.md`), dann die erste Version mit Tests schreiben und die Statuszeilen durch echte Ergebnisse ersetzen.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): die Karte der Suite, ihre Architektur, die Konventionen und die gemeinsamen Prüfungen
* Geplante Beziehungen, noch nicht gebaut (EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-MANUFACTURING-PROFILE, EH3D-COMPONENT-INTELLIGENCE, EH3D-LAB-BRIDGE): siehe [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Dokumentation

* [Die Konventionen der Suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Änderungsprotokoll](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Ablauf zwischen den Programmen](docs/SUITE_FLOW.md): ein Beispielprojekt durch fünf Programme der Suite, Schritt für Schritt.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.

## 🤝 Mitwirken und Community

* Führe vor einem Pull Request `python -I tools/ci_validate.py` und die Tests der Basis aus: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Das README gibt es in acht Sprachen: Eine Textänderung wird in allen acht Dateien gemacht, und die beiden Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Melde eine Schwachstelle privat: [SECURITY.md](SECURITY.md). Fragen, Ideen und Meldungen: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
