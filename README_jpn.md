<!-- =============================================================================
EH3D-PROJECT-PASSPORT
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_PROJECT_PASSPORT_BANNER.svg" alt="EH3D-PROJECT-PASSPORT banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-PROJECT-PASSPORT

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-PROJECT-PASSPORT：プロジェクトの技術パスポート。ツール、ハッシュ付きの入出力ファイル、検査、制限事項、保留中の決定。初期のコードがあります。

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-182-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**正直さの確認 - 今日実際に動くもの：** パスポート（空でも常に書かれるセクションを持つ JSON ファイル）を読み、不正なハッシュ、安全でないパス、重複、バージョンのないツールを見つけ、正規化した内容の SHA-256 を表示し、フォルダー（読み取りのみ）のファイルと比べて欠落や変更を見つけ、2 つのパスポートを比較し、パスポートを書くためのファイル参照を表示する Rust のライブラリとコマンドラインがあります。すべて自身のテストが作ったデータでしか動かしていません。さらに、スイートの `.eh3d` プロジェクトのパスポートを作成し（`from-project`：プログラムとバージョン、各ブランチの内容ハッシュ、プロジェクトの読み取りで見つかった問題）、その後に変化したブランチを知らせます。コマンドラインは 8 言語に対応します。存在しないもの：製造ファイルや基板の部品のパスポートへの取り込み、公開鍵による署名、製造ファイルの再構築。`from-project --history` と `--check` は、EH3D-DESIGN-HISTORY の履歴と検査レポートをハッシュと判定とともに記録します。 `from-project --profile` は製造プロファイルを名前・版・ハッシュで引用し、パスポートにはプロジェクトが示すソフトウェア部品とチップが一覧されます。

---

> **安全性とセキュリティの現状：** このリポジトリは最初の段階で、安全装置ではありません。ここに書かれたことが、機械とそのコントローラーの上限、インターロック、非常停止の代わりになることはありません。

## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.1.1` |
| 成熟度 | 足場 |
| テスト | 182 |
| 技術スタック | Rust, Python 3.10+ |
| 実機での動作 | まだハードウェアでは実行していません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [リポジトリの構成](#-リポジトリの構成) · [関連プロジェクト](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| リポジトリ チェック | 🟡 | リポジトリ チェック、画像のチェック、基盤の 68 件のテストは CI で実行され、通っています。 |
| テスト | 🟡 | Rust コードの 116 件と基盤の 68 件のテストがコンピューター上で成功します。使うのはテスト自身が作ったデータだけで、固定シードの故障（ファイルの欠落・改変・切り詰め・追記・フォルダへの置き換え）を与えた模擬プロジェクトフォルダとその修復も含みます。 |
| 実機 | 🟠 | どの機械やボードでも実行していません。ここにあるものは、ハードウェア上で試していません。 |
| 計画中の機能 | 🟠 | 作成済み：パスポートのセクション、検査、正規化ハッシュ、フォルダーのファイルとの比較、2 つのパスポートの比較、`.eh3d` プロジェクトのパスポート。未作成：プロジェクトからの基板の部品の取り込み、製造ファイルの再構築、公開鍵による署名。 |
| 要件 | 🟠 | 34 件の要件のうち、28 件は実装済み、6 件はプロトタイプです。検証済みのものはなく、テストのプロジェクトファイルは 1 つのプログラムが自身の例から書いたものです。 |

## 🎯 概要

* **あるもの：** ウィンドウのないライブラリとコマンドラインで、パスポートを検査し（`check`）、フォルダーと比べ（`verify`）、ハッシュを表示し（`hash`）、2 つのパスポートを比較し（`compare`）、ファイルのハッシュを求めます（`hashfiles`）。 鍵でパスポートに封印し、封印を検証します（`seal`、`verify-seal`）：共有秘密による鍵付きハッシュで、封印後にパスポートが変更されていないことを示します。任意であり、鍵は決して表示されず、封印のないパスポートも従来どおり有効です。 `from-project --history` と `--check` は、EH3D-DESIGN-HISTORY の履歴と検査レポートをハッシュと判定とともに記録します。 **計画中：** 基板の部品のパスポートへの取り込み、製造ファイルの再構築、任意の署名、サーバーのタスクの一種。

## 🧩 EH3D での役割

EH3D-PROJECT-PASSPORT は EH3D Fabrication Suite の PHOENIX ファミリーの一部です。何をするか、まだ何をしないか、要件、他のリポジトリとの関係は `docs/` フォルダーに書かれています。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-PROJECT-PASSPORT のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>

このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🖼️ スクリーンショット

<p align="center">
  <img src="images/screens/project-passport-01-cli.png" alt="ファイルの参照を書き出し、パスポートを検査し、変更されたファイルを見つけるコマンドライン" width="100%">
</p>

<p align="center"><em>コマンドライン：`hashfiles` はパスポート用のファイル参照を表示し、`check` は正しいパスポートに問題を見つけず（終了コード 0）、`verify` はファイルの内容がパスポートの記録と違うと `PHOENIX-PASS-005` を報告します（終了コード 1）。</em></p>

## 🚀 クイックスタート

チェックには Python 3.10 以降、コードには Rust ツールチェーンが必要です。リポジトリ EH3D-COMMON をこのリポジトリの隣にクローンしておく必要があります。共有クレートはそこからパスで取り込みます。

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

## 🧪 テスト

コードには 116 件のテスト（`cargo test`）、基盤には 68 件のテスト（`python -I -m unittest discover -s tools -p "test_*.py"`）があり、すべてコンピューター上で通っています。CI は、リポジトリ チェック、画像のチェック、基盤のテストに加え、Rust コードについては書式チェック、警告をエラーとする clippy、そしてテストを Linux と Windows で実行します。

## 🏗️ ビルドとリリース

バージョンは `VERSION` ファイルと `eh3d.project.json` にあり、各バージョンには [CHANGELOG.md](CHANGELOG.md) の項目があります。`cargo build --release` でライブラリと `eh3d-project-passport` プログラムをビルドし、リリースは GitHub で公開されます。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-PROJECT-PASSPORT のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-PROJECT-PASSPORT/
├── docs/
│   ├── architecture.json structure.json         2 つの図のデータ
│   ├── SCOPE.md REQUIREMENTS.md                 範囲と、要件一覧およびそれぞれのテスト
│   ├── DEPENDENCIES.md THREAT_MODEL.md          他のリポジトリとの関係と脅威モデル
│   ├── DECISIONS.md STATUS.md                   適用される決定事項と正直な状況
│   ├── NOT_YET.md RULES.md                      後回しにしたアイデアとコードの記述規則
│   ├── SUITE_FLOW.md                            5 つのプログラムを通る 1 つの例
│   └── adr/                                     承認された決定の記録
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── src/                                         ライブラリとコマンドライン
├── tests/                                       テスト（要件とプログラム間の流れを含む）
├── Cargo.toml Cargo.lock deny.toml              Rust パッケージと依存関係の方針
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── tools/                                       リポジトリ チェック、そのテスト、画像のツール
├── images/                                      バナーとアーキテクチャ・リポジトリ構成の図
├── .github/                                     CI とダッシュボードのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── VERSION                                      リポジトリのバージョン
├── CHANGELOG.md                                 各バージョンの変更点
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点で分かっている制限**

* 初期のコード：自身のテストのデータと、PHOENIX-CAD が自身の例から書いたプロジェクトファイルでしか動かしていません。プロジェクトから取り込むのはプログラムとブランチだけで（履歴と検査レポートは `--history` と `--check` で指定したファイルから記録します）、公開鍵による署名もしません。

**次のステップ**

* このプロジェクトが依存する契約が承認されるのを待ち（`docs/DEPENDENCIES.md` を参照）、その後テスト付きで最初のバージョンを書き、状態の行を実際の結果に置き換えます。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS)：スイートの地図、アーキテクチャ、規約、共有チェック
* 計画中の関係（未構築）（EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-MANUFACTURING-PROFILE, EH3D-COMPONENT-INTELLIGENCE, EH3D-LAB-BRIDGE）：[docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) を参照

## 📚 ドキュメント

* [スイートの規約](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [プログラム間の流れ](docs/SUITE_FLOW.md)： 1 つの例のプロジェクトがスイートの 5 つのプログラムを順に通る流れ。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。

## 🤝 コントリビュートとコミュニティ

* プル リクエストの前に `python -I tools/ci_validate.py` と基盤のテストを実行してください。すべて通る必要があります。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照してください。
* README は 8 言語あります。文章を変更するときは 8 つのファイルすべてを変更し、2 つの図は `docs/architecture.json` と `docs/structure.json` から `tools/make_architecture.py` と `tools/make_structure.py` で描画します。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問、アイデア、報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
