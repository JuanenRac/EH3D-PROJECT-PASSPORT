// =============================================================================
// EH3D-PROJECT-PASSPORT - src/texts.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the command line says, in the eight languages of the suite (English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese).
//! Codes, paths, hashes and the passport itself are data and never change with the language.

pub use eh3d_i18n::{fill, Lang};

/// One text in the eight languages, in the order of [`Lang::ALL`].
pub type Text = [&'static str; 8];

macro_rules! texts {
    ($($(#[$doc:meta])* $name:ident = $value:expr;)*) => {
        $( $(#[$doc])* pub const $name: Text = $value; )*
        /// Every text, for the test of the table.
        pub const TABLE: &[Text] = &[$($name),*];
    };
}

texts! {
    /// The usage of the command line.
    USAGE = [
        "eh3d-project-passport [--config FILE] [--lang CODE] <command>\n\n  check <passport.json>                    list what is wrong in the passport: bad hashes, unsafe paths, duplicates, tools without a version\n  verify <passport.json> <folder>          compare the files and the .eh3d project of the folder with the passport (the folder is only read)\n  from-project <folder> <project.eh3d> [--created TEXT] [--history FILE] [--check NAME=FILE]... [--profile FILE]...\n                                           print the passport of a project file of the suite (the path of the file is relative to the folder)\n                                           --history: record a history of EH3D-DESIGN-HISTORY; --check: record the report of a check (paths relative to the folder)\n                                           --profile: cite a manufacturing profile (a file written by cite of EH3D-MANUFACTURING-PROFILE)\n  hash <passport.json>                     print the SHA-256 of the canonical passport\n  compare <a.json> <b.json>                print what differs between two passports\n  seal <passport.json> <key-file>          print the optional seal of the passport (an HMAC-SHA256 of its hash made with the key of the file; the key is never printed)\n  verify-seal <passport.json> <seal.json> <key-file>\n                                           say whether the passport is the one that was sealed with that key (exit 1 when it is not)\n  hashfiles <folder> <path>...             print the references (path and SHA-256) of files of the folder, for writing a passport\n\nLanguages: en es de fr it ja zh pt. Exit codes: 0 nothing found or equal, 1 findings or different, 2 unusable input.\n",
        "eh3d-project-passport [--config ARCHIVO] [--lang CODIGO] <orden>\n\n  check <pasaporte.json>                   enumera lo que está mal en el pasaporte: huellas incorrectas, rutas inseguras, duplicados, herramientas sin versión\n  verify <pasaporte.json> <carpeta>        compara los archivos y el proyecto .eh3d de la carpeta con el pasaporte (la carpeta solo se lee)\n  from-project <carpeta> <proyecto.eh3d> [--created TEXTO] [--history ARCHIVO] [--check NAME=ARCHIVO]... [--profile ARCHIVO]...\n                                           muestra el pasaporte de un archivo de proyecto de la suite (ruta relativa a la carpeta)\n                                           --history: registra un historial de EH3D-DESIGN-HISTORY; --check: registra el informe de una comprobación (rutas relativas a la carpeta)\n                                           --profile: cita un perfil de fabricación (archivo escrito por cite de EH3D-MANUFACTURING-PROFILE)\n  hash <pasaporte.json>                    muestra el SHA-256 del pasaporte canónico\n  compare <a.json> <b.json>                muestra lo que difiere entre dos pasaportes\n  seal <pasaporte.json> <archivo-clave>    muestra el sello opcional del pasaporte (HMAC-SHA256 de su huella con la clave del archivo; la clave nunca se muestra)\n  verify-seal <pasaporte.json> <sello.json> <archivo-clave>\n                                           dice si el pasaporte es el que se selló con esa clave (salida 1 si no lo es)\n  hashfiles <carpeta> <ruta>...            muestra las referencias (ruta y SHA-256) de archivos de la carpeta\n\nIdiomas: en es de fr it ja zh pt. Códigos de salida: 0 nada o igual, 1 hallazgos o diferencias, 2 entrada inutilizable.\n",
        "eh3d-project-passport [--config DATEI] [--lang CODE] <Befehl>\n\n  check <pass.json>                        listet Fehler im Pass auf: falsche Hashes, unsichere Pfade, Duplikate, Werkzeuge ohne Version\n  verify <pass.json> <Ordner>              vergleicht die Dateien und das .eh3d-Projekt des Ordners mit dem Pass (der Ordner wird nur gelesen)\n  from-project <Ordner> <projekt.eh3d> [--created TEXT] [--history DATEI] [--check NAME=DATEI]... [--profile DATEI]...\n                                           gibt den Pass einer Projektdatei der Suite aus (Pfad relativ zum Ordner)\n                                           --history: erfasst einen Verlauf von EH3D-DESIGN-HISTORY; --check: erfasst den Bericht einer Prüfung (Pfade relativ zum Ordner)\n                                           --profile: zitiert ein Fertigungsprofil (Datei aus cite von EH3D-MANUFACTURING-PROFILE)\n  hash <pass.json>                         gibt den SHA-256 des kanonischen Passes aus\n  compare <a.json> <b.json>                zeigt die Unterschiede zweier Pässe\n  seal <pass.json> <Schlüsseldatei>        gibt das optionale Siegel aus (HMAC-SHA256 des Hashs mit dem Schlüssel; der Schlüssel wird nie ausgegeben)\n  verify-seal <pass.json> <siegel.json> <Schlüsseldatei>\n                                           sagt, ob der Pass der mit diesem Schlüssel versiegelte ist (Exit 1, wenn nicht)\n  hashfiles <Ordner> <Pfad>...             gibt die Verweise (Pfad und SHA-256) von Dateien des Ordners aus\n\nSprachen: en es de fr it ja zh pt. Exit-Codes: 0 nichts gefunden oder gleich, 1 Befunde oder Unterschiede, 2 unbrauchbare Eingabe.\n",
        "eh3d-project-passport [--config FICHIER] [--lang CODE] <commande>\n\n  check <passeport.json>                   liste les erreurs du passeport : empreintes incorrectes, chemins dangereux, doublons, outils sans version\n  verify <passeport.json> <dossier>        compare les fichiers et le projet .eh3d du dossier avec le passeport (le dossier est seulement lu)\n  from-project <dossier> <projet.eh3d> [--created TEXTE] [--history FICHIER] [--check NAME=FICHIER]... [--profile FICHIER]...\n                                           affiche le passeport d'un fichier de projet de la suite (chemin relatif au dossier)\n                                           --history : enregistre un historique d'EH3D-DESIGN-HISTORY ; --check : enregistre le rapport d'une vérification (chemins relatifs au dossier)\n                                           --profile : cite un profil de fabrication (fichier écrit par cite d'EH3D-MANUFACTURING-PROFILE)\n  hash <passeport.json>                    affiche le SHA-256 du passeport canonique\n  compare <a.json> <b.json>                affiche les différences entre deux passeports\n  seal <passeport.json> <fichier-clé>      affiche le sceau facultatif (HMAC-SHA256 de l'empreinte avec la clé ; la clé n'est jamais affichée)\n  verify-seal <passeport.json> <sceau.json> <fichier-clé>\n                                           indique si le passeport est celui scellé avec cette clé (code 1 sinon)\n  hashfiles <dossier> <chemin>...          affiche les références (chemin et SHA-256) de fichiers du dossier\n\nLangues : en es de fr it ja zh pt. Codes de sortie : 0 rien ou égal, 1 constats ou différences, 2 entrée inutilisable.\n",
        "eh3d-project-passport [--config FILE] [--lang CODICE] <comando>\n\n  check <passaporto.json>                  elenca ciò che non va nel passaporto: hash errati, percorsi non sicuri, duplicati, strumenti senza versione\n  verify <passaporto.json> <cartella>      confronta i file e il progetto .eh3d della cartella con il passaporto (la cartella viene solo letta)\n  from-project <cartella> <progetto.eh3d> [--created TESTO] [--history FILE] [--check NAME=FILE]... [--profile FILE]...\n                                           stampa il passaporto di un file di progetto della suite (percorso relativo alla cartella)\n                                           --history: registra una cronologia di EH3D-DESIGN-HISTORY; --check: registra il rapporto di una verifica (percorsi relativi alla cartella)\n                                           --profile: cita un profilo di produzione (file scritto da cite di EH3D-MANUFACTURING-PROFILE)\n  hash <passaporto.json>                   stampa lo SHA-256 del passaporto canonico\n  compare <a.json> <b.json>                stampa le differenze tra due passaporti\n  seal <passaporto.json> <file-chiave>     stampa il sigillo facoltativo (HMAC-SHA256 dell'hash con la chiave; la chiave non è mai stampata)\n  verify-seal <passaporto.json> <sigillo.json> <file-chiave>\n                                           dice se il passaporto è quello sigillato con quella chiave (uscita 1 se non lo è)\n  hashfiles <cartella> <percorso>...       stampa i riferimenti (percorso e SHA-256) di file della cartella\n\nLingue: en es de fr it ja zh pt. Codici di uscita: 0 nulla o uguale, 1 rilievi o differenze, 2 input inutilizzabile.\n",
        "eh3d-project-passport [--config ファイル] [--lang コード] <コマンド>\n\n  check <passport.json>                    パスポートの問題（不正なハッシュ、危険なパス、重複、版のないツール）を一覧表示する\n  verify <passport.json> <フォルダー>      フォルダーのファイルと .eh3d プロジェクトをパスポートと照合する（読み取りのみ）\n  from-project <フォルダー> <project.eh3d> [--created テキスト] [--history ファイル] [--check NAME=ファイル]... [--profile ファイル]...\n                                           スイートのプロジェクトファイルのパスポートを表示する（パスはフォルダーからの相対）\n                                           --history: EH3D-DESIGN-HISTORY の履歴を記録、--check: 検査の報告を記録（パスはフォルダーからの相対）\n                                           --profile: 製造プロファイルを引用（EH3D-MANUFACTURING-PROFILE の cite が書いたファイル）\n  hash <passport.json>                     正規化したパスポートの SHA-256 を表示する\n  compare <a.json> <b.json>                2つのパスポートの違いを表示する\n  seal <passport.json> <鍵ファイル>        任意の封印（鍵による HMAC-SHA256）を表示する。鍵は表示されない\n  verify-seal <passport.json> <seal.json> <鍵ファイル>\n                                           その鍵で封印されたパスポートかを示す（違えば終了コード 1）\n  hashfiles <フォルダー> <パス>...         フォルダー内のファイルの参照（パスと SHA-256）を表示する\n\n言語: en es de fr it ja zh pt。終了コード: 0 問題なし・同一、1 指摘・差異あり、2 使えない入力。\n",
        "eh3d-project-passport [--config 文件] [--lang 代码] <命令>\n\n  check <passport.json>                    列出护照中的问题：错误的哈希、不安全的路径、重复项、没有版本的工具\n  verify <passport.json> <文件夹>          将文件夹中的文件和 .eh3d 项目与护照比较（仅读取文件夹）\n  from-project <文件夹> <project.eh3d> [--created 文本] [--history 文件] [--check NAME=文件]... [--profile 文件]...\n                                           打印套件项目文件的护照（文件路径相对于文件夹）\n                                           --history：记录 EH3D-DESIGN-HISTORY 的历史；--check：记录一项检查的报告（路径相对于文件夹）\n                                           --profile：引用制造配置文件（由 EH3D-MANUFACTURING-PROFILE 的 cite 写出的文件）\n  hash <passport.json>                     打印规范化护照的 SHA-256\n  compare <a.json> <b.json>                打印两本护照的差异\n  seal <passport.json> <密钥文件>          打印可选封印（用密钥对哈希做 HMAC-SHA256；密钥从不打印）\n  verify-seal <passport.json> <seal.json> <密钥文件>\n                                           判断护照是否是用该密钥封印的那本（否则退出码 1）\n  hashfiles <文件夹> <路径>...             打印文件夹中文件的引用（路径和 SHA-256）\n\n语言：en es de fr it ja zh pt。退出码：0 无问题或相同，1 有发现或差异，2 输入无法使用。\n",
        "eh3d-project-passport [--config FICHEIRO] [--lang CÓDIGO] <comando>\n\n  check <passaporte.json>                  enumera o que está errado no passaporte: hashes incorretos, caminhos inseguros, duplicados, ferramentas sem versão\n  verify <passaporte.json> <pasta>         compara os ficheiros e o projeto .eh3d da pasta com o passaporte (a pasta só é lida)\n  from-project <pasta> <projeto.eh3d> [--created TEXTO] [--history FICHEIRO] [--check NAME=FICHEIRO]... [--profile FICHEIRO]...\n                                           mostra o passaporte de um ficheiro de projeto da suite (caminho relativo à pasta)\n                                           --history: regista um histórico do EH3D-DESIGN-HISTORY; --check: regista o relatório de uma verificação (caminhos relativos à pasta)\n                                           --profile: cita um perfil de fabrico (ficheiro escrito pelo cite do EH3D-MANUFACTURING-PROFILE)\n  hash <passaporte.json>                   mostra o SHA-256 do passaporte canónico\n  compare <a.json> <b.json>                mostra o que difere entre dois passaportes\n  seal <passaporte.json> <ficheiro-chave>  mostra o selo opcional (HMAC-SHA256 do hash com a chave; a chave nunca é mostrada)\n  verify-seal <passaporte.json> <selo.json> <ficheiro-chave>\n                                           diz se o passaporte é o que foi selado com essa chave (saída 1 se não for)\n  hashfiles <pasta> <caminho>...           mostra as referências (caminho e SHA-256) de ficheiros da pasta\n\nIdiomas: en es de fr it ja zh pt. Códigos de saída: 0 nada ou igual, 1 constatações ou diferenças, 2 entrada inutilizável.\n",
    ];
    /// Before an error message.
    ERROR = ["error: {0}", "error: {0}", "Fehler: {0}", "erreur : {0}", "errore: {0}", "エラー: {0}", "错误：{0}", "erro: {0}"];
    /// The result could not be written.
    NOT_WRITTEN = ["the result could not be written: {0}", "no se pudo escribir el resultado: {0}", "das Ergebnis konnte nicht geschrieben werden: {0}", "le résultat n'a pas pu être écrit : {0}", "impossibile scrivere il risultato: {0}", "結果を書き込めませんでした: {0}", "无法写出结果：{0}", "não foi possível escrever o resultado: {0}"];
    /// How many findings.
    SUMMARY = ["# {0} findings", "# {0} hallazgos", "# {0} Befunde", "# {0} constats", "# {0} rilievi", "# 指摘 {0} 件", "# {0} 条发现", "# {0} constatações"];
    /// The seal is good.
    SEAL_VALID = ["valid: the passport is the one that was sealed", "válido: el pasaporte es el que se selló", "gültig: der Pass ist der versiegelte", "valide : le passeport est celui qui a été scellé", "valido: il passaporto è quello sigillato", "有効: 封印されたパスポートと同じです", "有效：护照与封印时一致", "válido: o passaporte é o que foi selado"];
    /// The passport changed.
    SEAL_MODIFIED = ["not valid: the seal covers another passport (it was changed after it was sealed)", "no válido: el sello cubre otro pasaporte (se cambió después de sellarlo)", "ungültig: das Siegel deckt einen anderen Pass ab (er wurde nach dem Versiegeln geändert)", "non valide : le sceau couvre un autre passeport (modifié après le scellement)", "non valido: il sigillo copre un altro passaporto (modificato dopo il sigillo)", "無効: 封印は別のパスポートのものです（封印後に変更されました）", "无效：封印对应另一本护照（封印后被修改过）", "inválido: o selo cobre outro passaporte (foi alterado depois de selado)"];
    /// Another key.
    SEAL_WRONG = ["not valid: the keyed hash does not match (another key, or a forged seal)", "no válido: el hash con clave no coincide (otra clave o un sello falsificado)", "ungültig: der Schlüssel-Hash passt nicht (anderer Schlüssel oder gefälschtes Siegel)", "non valide : le code à clé ne correspond pas (autre clé ou sceau falsifié)", "non valido: l'hash con chiave non corrisponde (altra chiave o sigillo falsificato)", "無効: 鍵付きハッシュが一致しません（別の鍵か偽造された封印）", "无效：带密钥的哈希不匹配（密钥不同或封印被伪造）", "inválido: o hash com chave não coincide (outra chave ou selo falsificado)"];
    /// A tool without a version.
    F_NO_VERSION = ["the tool has no version", "la herramienta no tiene versión", "das Werkzeug hat keine Version", "l'outil n'a pas de version", "lo strumento non ha versione", "ツールにバージョンがありません", "工具没有版本", "a ferramenta não tem versão"];
    /// A tool listed twice.
    F_TOOL_TWICE = ["the tool is listed more than once", "la herramienta aparece más de una vez", "das Werkzeug ist mehrfach aufgeführt", "l'outil est listé plusieurs fois", "lo strumento è elencato più volte", "ツールが複数回記載されています", "工具重复列出", "a ferramenta está listada mais de uma vez"];
    /// Not a safe path.
    F_UNSAFE = ["not a safe relative path", "no es una ruta relativa segura", "kein sicherer relativer Pfad", "ce n'est pas un chemin relatif sûr", "non è un percorso relativo sicuro", "安全な相対パスではありません", "不是安全的相对路径", "não é um caminho relativo seguro"];
    /// Not a hash.
    F_HASH = ["not 64 lower-case hexadecimal digits", "no son 64 cifras hexadecimales en minúscula", "keine 64 hexadezimalen Kleinbuchstaben", "ce ne sont pas 64 chiffres hexadécimaux en minuscules", "non sono 64 cifre esadecimali minuscole", "小文字の16進数64桁ではありません", "不是 64 位小写十六进制数", "não são 64 dígitos hexadecimais minúsculos"];
    /// A file listed twice.
    F_FILE_TWICE = ["listed more than once among the {0}s", "aparece más de una vez ({0})", "mehrfach aufgeführt ({0})", "listé plusieurs fois ({0})", "elencato più volte ({0})", "複数回記載されています（{0}）", "重复列出（{0}）", "listado mais de uma vez ({0})"];
    /// A check listed twice.
    F_CHECK_TWICE = ["the check is listed more than once", "la comprobación aparece más de una vez", "die Prüfung ist mehrfach aufgeführt", "la vérification est listée plusieurs fois", "la verifica è elencata più volte", "検査が複数回記載されています", "检查项重复列出", "a verificação está listada mais de uma vez"];
    /// The hash of a report.
    F_REPORT_HASH = ["the hash of the report is not 64 lower-case hexadecimal digits", "la huella del informe no son 64 cifras hexadecimales en minúscula", "der Hash des Berichts sind keine 64 hexadezimalen Kleinbuchstaben", "l'empreinte du rapport n'est pas faite de 64 chiffres hexadécimaux en minuscules", "l'hash del rapporto non è di 64 cifre esadecimali minuscole", "レポートのハッシュが小文字の16進数64桁ではありません", "报告的哈希不是 64 位小写十六进制数", "o hash do relatório não tem 64 dígitos hexadecimais minúsculos"];
    /// The path of a record.
    F_RECORD_PATH = ["the data file of the record is not a safe relative path", "el archivo de datos del registro no es una ruta relativa segura", "die Datendatei des Eintrags ist kein sicherer relativer Pfad", "le fichier de données de l'enregistrement n'est pas un chemin relatif sûr", "il file di dati della registrazione non è un percorso relativo sicuro", "記録のデータファイルが安全な相対パスではありません", "记录的数据文件不是安全的相对路径", "o ficheiro de dados do registo não é um caminho relativo seguro"];
    /// The hash of a record.
    F_RECORD_HASH = ["the hash of the record is not 64 lower-case hexadecimal digits", "la huella del registro no son 64 cifras hexadecimales en minúscula", "der Hash des Eintrags sind keine 64 hexadezimalen Kleinbuchstaben", "l'empreinte de l'enregistrement n'est pas faite de 64 chiffres hexadécimaux en minuscules", "l'hash della registrazione non è di 64 cifre esadecimali minuscole", "記録のハッシュが小文字の16進数64桁ではありません", "记录的哈希不是 64 位小写十六进制数", "o hash do registo não tem 64 dígitos hexadecimais minúsculos"];
    /// A record listed twice.
    F_RECORD_TWICE = ["the record is listed more than once", "el registro aparece más de una vez", "der Eintrag ist mehrfach aufgeführt", "l'enregistrement est listé plusieurs fois", "la registrazione è elencata più volte", "記録が複数回記載されています", "记录重复列出", "o registo está listado mais de uma vez"];
    /// A file that was not read.
    F_NOT_READ = ["not a safe relative path, so it was not read", "no es una ruta relativa segura, así que no se leyó", "kein sicherer relativer Pfad, daher nicht gelesen", "chemin relatif non sûr, donc non lu", "percorso relativo non sicuro, quindi non letto", "安全な相対パスではないため読み取っていません", "不是安全的相对路径，因此未读取", "não é um caminho relativo seguro, por isso não foi lido"];
    /// A missing file.
    F_MISSING = ["the file is not in the folder", "el archivo no está en la carpeta", "die Datei ist nicht im Ordner", "le fichier n'est pas dans le dossier", "il file non è nella cartella", "ファイルがフォルダーにありません", "文件夹中没有该文件", "o ficheiro não está na pasta"];
    /// A changed file.
    F_MISMATCH = ["the content is no longer what the passport recorded", "el contenido ya no es el que registró el pasaporte", "der Inhalt ist nicht mehr der im Pass erfasste", "le contenu n'est plus celui enregistré dans le passeport", "il contenuto non è più quello registrato nel passaporto", "内容がパスポートの記録と異なります", "内容已与护照记录不符", "o conteúdo já não é o que o passaporte registou"];
    /// A branch listed twice.
    F_BRANCH_TWICE = ["the branch is listed more than once", "la rama aparece más de una vez", "der Zweig ist mehrfach aufgeführt", "la branche est listée plusieurs fois", "il ramo è elencato più volte", "ブランチが複数回記載されています", "分支重复列出", "o ramo está listado mais de uma vez"];
    /// The content hash of a branch.
    F_BRANCH_HASH = ["the content hash of the branch is not 64 lower-case hexadecimal digits", "la huella de contenido de la rama no son 64 cifras hexadecimales en minúscula", "der Inhalts-Hash des Zweigs sind keine 64 hexadezimalen Kleinbuchstaben", "l'empreinte de contenu de la branche n'est pas faite de 64 chiffres hexadécimaux en minuscules", "l'hash del contenuto del ramo non è di 64 cifre esadecimali minuscole", "ブランチの内容ハッシュが小文字の16進数64桁ではありません", "分支的内容哈希不是 64 位小写十六进制数", "o hash de conteúdo do ramo não tem 64 dígitos hexadecimais minúsculos"];
    /// A project that cannot be read.
    F_PROJECT_UNREADABLE = ["the project file cannot be read: {0}", "no se puede leer el archivo de proyecto: {0}", "die Projektdatei kann nicht gelesen werden: {0}", "le fichier de projet ne peut pas être lu : {0}", "impossibile leggere il file di progetto: {0}", "プロジェクトファイルを読み取れません: {0}", "无法读取项目文件：{0}", "não é possível ler o ficheiro de projeto: {0}"];
    /// Another project.
    F_PROJECT_OTHER = ["this is another project (identity {0})", "es otro proyecto (identidad {0})", "das ist ein anderes Projekt (Kennung {0})", "c'est un autre projet (identifiant {0})", "è un altro progetto (identità {0})", "別のプロジェクトです（識別子 {0}）", "这是另一个项目（标识 {0}）", "é outro projeto (identidade {0})"];
    /// A branch that changed.
    F_BRANCH_CHANGED = ["the branch is no longer what the passport recorded", "la rama ya no es la que registró el pasaporte", "der Zweig ist nicht mehr der im Pass erfasste", "la branche n'est plus celle enregistrée dans le passeport", "il ramo non è più quello registrato nel passaporto", "ブランチがパスポートの記録と異なります", "分支已与护照记录不符", "o ramo já não é o que o passaporte registou"];
    /// A branch that is gone.
    F_BRANCH_MISSING = ["the branch is not in the project", "la rama no está en el proyecto", "der Zweig ist nicht im Projekt", "la branche n'est pas dans le projet", "il ramo non è nel progetto", "ブランチがプロジェクトにありません", "项目中没有该分支", "o ramo não está no projeto"];
    /// A branch nobody recorded.
    F_BRANCH_NEW = ["the project has a branch that the passport does not record", "el proyecto tiene una rama que el pasaporte no registra", "das Projekt hat einen Zweig, den der Pass nicht erfasst", "le projet a une branche que le passeport n'enregistre pas", "il progetto ha un ramo che il passaporto non registra", "プロジェクトにパスポートにないブランチがあります", "项目中有护照未记录的分支", "o projeto tem um ramo que o passaporte não regista"];
    /// What the project reader found.
    F_PROJECT_FINDING = ["the project reports: {0}", "el proyecto indica: {0}", "das Projekt meldet: {0}", "le projet signale : {0}", "il progetto segnala: {0}", "プロジェクトの指摘: {0}", "项目报告：{0}", "o projeto indica: {0}"];
    /// The hash of a cited profile.
    F_PROFILE_HASH = ["the hash of the cited profile is not 64 lower-case hexadecimal digits", "la huella del perfil citado no son 64 cifras hexadecimales en minúscula", "der Hash des zitierten Profils sind keine 64 hexadezimalen Kleinbuchstaben", "l'empreinte du profil cité n'est pas faite de 64 chiffres hexadécimaux en minuscules", "l'hash del profilo citato non è di 64 cifre esadecimali minuscole", "引用したプロファイルのハッシュが小文字の16進数64桁ではありません", "所引用配置文件的哈希不是 64 位小写十六进制数", "o hash do perfil citado não tem 64 dígitos hexadecimais minúsculos"];
    /// A citation listed twice.
    F_PROFILE_TWICE = ["the profile is cited more than once", "el perfil se cita más de una vez", "das Profil ist mehrfach zitiert", "le profil est cité plusieurs fois", "il profilo è citato più volte", "プロファイルが複数回引用されています", "配置文件重复引用", "o perfil é citado mais de uma vez"];
    /// A section word: profile.
    W_PROFILE = ["profile", "perfil", "Profil", "profil", "profilo", "プロファイル", "配置文件", "perfil"];
    /// A section word: component.
    W_COMPONENT = ["component", "componente", "Bauteil", "composant", "componente", "部品", "组件", "componente"];
    /// A section word: tool.
    W_TOOL = ["tool", "herramienta", "Werkzeug", "outil", "strumento", "ツール", "工具", "ferramenta"];
    /// A section word: input.
    W_INPUT = ["input", "entrada", "Eingabe", "entrée", "ingresso", "入力", "输入", "ficheiro de entrada"];
    /// A section word: output.
    W_OUTPUT = ["output", "salida", "Ausgabe", "sortie", "uscita", "出力", "输出", "ficheiro de saída"];
    /// A section word: check.
    W_CHECK = ["check", "comprobación", "Prüfung", "vérification", "verifica", "検査", "检查", "verificação"];
    /// A section word: record.
    W_RECORD = ["record", "registro", "Eintrag", "enregistrement", "registrazione", "記録", "记录", "registo"];
    /// A section word: limitation.
    W_LIMITATION = ["limitation", "limitación", "Einschränkung", "limitation connue", "limitazione", "制限", "限制", "limitação"];
    /// A section word: pending decision.
    W_PENDING = ["pending", "pendiente", "offen", "en attente", "in sospeso", "保留", "待定", "pendente"];
    /// A section word: branch.
    W_BRANCH = ["branch", "rama", "Zweig", "branche", "ramo", "ブランチ", "分支", "ramo do projeto"];
    /// A section word: the project file.
    W_PROJECT_FILE = ["project file", "archivo de proyecto", "Projektdatei", "fichier de projet", "file di progetto", "プロジェクトファイル", "项目文件", "ficheiro de projeto"];
    /// Something removed.
    C_REMOVED = ["{0} removed: {1}", "quitado ({0}): {1}", "entfernt ({0}): {1}", "retiré ({0}) : {1}", "rimosso ({0}): {1}", "削除（{0}）: {1}", "移除（{0}）：{1}", "removido ({0}): {1}"];
    /// Something added.
    C_ADDED = ["{0} added: {1}", "añadido ({0}): {1}", "hinzugefügt ({0}): {1}", "ajouté ({0}) : {1}", "aggiunto ({0}): {1}", "追加（{0}）: {1}", "新增（{0}）：{1}", "adicionado ({0}): {1}"];
    /// Something changed.
    C_CHANGED = ["{0} changed: {1}", "cambiado ({0}): {1}", "geändert ({0}): {1}", "modifié ({0}) : {1}", "modificato ({0}): {1}", "変更（{0}）: {1}", "更改（{0}）：{1}", "alterado ({0}): {1}"];
    /// The report of a check changed.
    C_REPORT = ["check report changed: {0}", "cambió el informe de la comprobación: {0}", "Prüfbericht geändert: {0}", "rapport de vérification modifié : {0}", "rapporto di verifica modificato: {0}", "検査レポートが変更されました: {0}", "检查报告已更改：{0}", "relatório da verificação alterado: {0}"];
    /// The name of the project changed.
    C_PROJECT = ["project changed: {0} -> {1}", "cambió el proyecto: {0} -> {1}", "Projekt geändert: {0} -> {1}", "projet modifié : {0} -> {1}", "progetto modificato: {0} -> {1}", "プロジェクトが変更されました: {0} -> {1}", "项目已更改：{0} -> {1}", "projeto alterado: {0} -> {1}"];
    /// The date changed.
    C_CREATED = ["created changed", "cambió la fecha de creación", "Erstellungsdatum geändert", "date de création modifiée", "data di creazione modificata", "作成日時が変更されました", "创建时间已更改", "data de criação alterada"];
    /// Something else changed.
    C_OTHER = ["other content changed", "cambió otro contenido", "anderer Inhalt geändert", "autre contenu modifié", "altro contenuto modificato", "その他の内容が変更されました", "其他内容已更改", "outro conteúdo alterado"];
    /// A configuration line that is not `key = value`.
    E_CONFIG_SYNTAX = ["configuration line {0}: expected `key = value`", "configuración, línea {0}: se esperaba `clave = valor`", "Konfiguration Zeile {0}: `Schlüssel = Wert` erwartet", "configuration ligne {0} : `clé = valeur` attendu", "configurazione riga {0}: atteso `chiave = valore`", "設定 {0} 行目: `キー = 値` の形式が必要です", "配置第 {0} 行：应为 `键 = 值`", "configuração, linha {0}: esperado `chave = valor`"];
    /// An unknown key.
    E_CONFIG_KEY = ["configuration line {0}: unknown key `{1}`", "configuración, línea {0}: clave desconocida `{1}`", "Konfiguration Zeile {0}: unbekannter Schlüssel `{1}`", "configuration ligne {0} : clé inconnue `{1}`", "configurazione riga {0}: chiave sconosciuta `{1}`", "設定 {0} 行目: 不明なキー `{1}`", "配置第 {0} 行：未知的键 `{1}`", "configuração, linha {0}: chave desconhecida `{1}`"];
    /// A bad value.
    E_CONFIG_VALUE = ["configuration line {0}: bad value for `{1}`", "configuración, línea {0}: valor no válido para `{1}`", "Konfiguration Zeile {0}: ungültiger Wert für `{1}`", "configuration ligne {0} : valeur incorrecte pour `{1}`", "configurazione riga {0}: valore non valido per `{1}`", "設定 {0} 行目: `{1}` の値が不正です", "配置第 {0} 行：`{1}` 的值无效", "configuração, linha {0}: valor inválido para `{1}`"];
    /// A seal that cannot be used.
    E_SEAL = ["the seal cannot be used: {0}", "no se puede usar el sello: {0}", "das Siegel kann nicht verwendet werden: {0}", "le sceau ne peut pas être utilisé : {0}", "impossibile usare il sigillo: {0}", "封印を使用できません: {0}", "无法使用封印：{0}", "não é possível usar o selo: {0}"];
    /// A passport that cannot be read.
    E_JSON = ["the passport cannot be read: {0}", "no se puede leer el pasaporte: {0}", "der Pass kann nicht gelesen werden: {0}", "le passeport ne peut pas être lu : {0}", "impossibile leggere il passaporto: {0}", "パスポートを読み取れません: {0}", "无法读取护照：{0}", "não é possível ler o passaporte: {0}"];
    /// Nothing to verify.
    E_NOTHING = ["the passport records no input, no output and no project file, so nothing was verified", "el pasaporte no registra entradas, salidas ni archivo de proyecto, así que no se verificó nada", "der Pass erfasst keine Eingaben, Ausgaben oder Projektdatei, also wurde nichts geprüft", "le passeport n'enregistre ni entrée, ni sortie, ni fichier de projet : rien n'a été vérifié", "il passaporto non registra ingressi, uscite né file di progetto, quindi nulla è stato verificato", "パスポートに入力・出力・プロジェクトファイルの記録がないため何も検証していません", "护照未记录任何输入、输出或项目文件，因此没有验证任何内容", "o passaporte não regista entradas, saídas nem ficheiro de projeto, por isso nada foi verificado"];
    /// An unsafe path.
    E_UNSAFE = ["unsafe path: {0}", "ruta insegura: {0}", "unsicherer Pfad: {0}", "chemin dangereux : {0}", "percorso non sicuro: {0}", "安全でないパス: {0}", "不安全的路径：{0}", "caminho inseguro: {0}"];
    /// A symbolic link.
    E_SYMLINK = ["{0} is a symbolic link; `reject_symlinks = off` in the settings follows links", "{0} es un enlace simbólico; `reject_symlinks = off` en los ajustes los sigue", "{0} ist ein symbolischer Link; `reject_symlinks = off` in den Einstellungen folgt Links", "{0} est un lien symbolique ; `reject_symlinks = off` dans les réglages suit les liens", "{0} è un collegamento simbolico; `reject_symlinks = off` nelle impostazioni li segue", "{0} はシンボリックリンクです。設定の `reject_symlinks = off` でリンクをたどります", "{0} 是符号链接；设置中 `reject_symlinks = off` 可跟随链接", "{0} é uma ligação simbólica; `reject_symlinks = off` nas definições segue as ligações"];
    /// A limit.
    E_TOO_LARGE = ["limit exceeded: {0}", "límite superado: {0}", "Grenze überschritten: {0}", "limite dépassée : {0}", "limite superato: {0}", "上限を超えました: {0}", "超出限制：{0}", "limite excedido: {0}"];
    /// A file that cannot be read.
    E_IO = ["cannot read {0}: {1}", "no se puede leer {0}: {1}", "{0} kann nicht gelesen werden: {1}", "impossible de lire {0} : {1}", "impossibile leggere {0}: {1}", "{0} を読み取れません: {1}", "无法读取 {0}：{1}", "não é possível ler {0}: {1}"];
    /// A file of another program that cannot be recorded.
    E_EVIDENCE = ["{0} cannot be recorded: {1}", "{0} no se puede registrar: {1}", "{0} kann nicht erfasst werden: {1}", "{0} ne peut pas être enregistré : {1}", "{0} non può essere registrato: {1}", "{0} を記録できません: {1}", "无法记录 {0}：{1}", "não é possível registar {0}: {1}"];
    /// A project that cannot be read.
    E_PROJECT = ["{0} is not a project that can be read: {1}", "{0} no es un proyecto legible: {1}", "{0} ist kein lesbares Projekt: {1}", "{0} n'est pas un projet lisible : {1}", "{0} non è un progetto leggibile: {1}", "{0} は読み取れるプロジェクトではありません: {1}", "{0} 不是可读取的项目：{1}", "{0} não é um projeto legível: {1}"];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_has_the_eight_languages_and_the_same_places() {
        eh3d_i18n::check_table(TABLE).unwrap();
    }
}
