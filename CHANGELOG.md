# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.1.2] - Stricter verification and a passport that cites more of the project

**Verification:** changed names and versions, contradictory reports and problems of the passport itself are told; the author is not checked.

**New:** write the passport to a file, require passing checks, cite manufacturing profiles and list the components of the project.

### Fixed

- **A changed name, program, version or format is told (fix):** `verify` compared only the content hash of each branch.
- **The size limit of the settings applies to the project file (fix).**
- **A key may be any bytes (fix):** a key file that was not text was refused.
- **`verify` also reports what is wrong in the passport itself, and says that the author was not checked (fix).**

- **A report that contradicts itself is refused (fix):** a `verdict` and a `passed` that say different things, or a `verdict` that is not a text, were recorded by one of the two.

### Added

- `from-project --out FILE` writes the passport itself: a failure leaves the file that was there, and no shell redirection changes its encoding.
- `check --require-pass` and `verify --require-pass` end with 1 and name every recorded check that does not say `pass`.
- A zizmor check of the GitHub workflows runs on every pull request and push that changes them; it is advice, only findings of high severity or above fail the run.

- **`from-project --profile FILE`:** the passport cites manufacturing profiles by name, kind, version and hash, from the file that `cite` of EH3D-MANUFACTURING-PROFILE writes; the option can be repeated, a file that is not a citation refuses the whole passport, `check` reports a bad hash or a repeated citation and `compare` says which citations changed.
- **Components of the project in the passport:** `from-project` lists the software components and the chips that the branches `code` and `firmware` state (their records and `inventory.cdx.json`); a list that cannot be read is written as a limitation, an encrypted branch is not opened and the parts of a board are not read.

## [0.1.1] - The flow between the five traceability programs

### Added

- **`from-project --history` and `--check`:** the passport records the history of EH3D-DESIGN-HISTORY (after checking its chain) and the reports of the checks, such as the report of EH3D-DESIGN-VERIFIER and the gate of EH3D-VALIDATION-LAB, by their hash and verdict, so `verify` says when any of them changed; a check of another revision is written as pending.
- **An example of the flow between the programs of the suite** (`docs/SUITE_FLOW.md`), with a test of the step of this program.

### Fixed

- **`--help` and `-h` print the usage and end with 0 (fix).** They printed it on the error output as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Added

- **The passport of a project of the suite:** `from-project <folder> <project.eh3d>` writes the passport of a `.eh3d` project: the programs and versions, the content hash of each branch, the check of the shared project reader, the encrypted branches as limitations and the branches out of date as pending. `verify` then tells which branch changed, is missing or was not recorded, whether it is another project and what the reader finds wrong (`PHOENIX-PASS-007` to `PHOENIX-PASS-012`). A branch is compared by its content, so a file saved again without changes is the same project; the section is optional, so existing passports keep their bytes, hash and seal. The project is never written. 8 new tests, with project files written by PHOENIX-CAD 0.2.2.

- **Eight languages:** the command line, its findings and errors speak English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese (`--lang`, or the language of the system). Codes and the passport itself do not change with the language.

### Changed

- **The documents follow the flow between the programs:** the eight README files, the documents in `docs/` and the repository tree state what the repository does now, with the current numbers of tests and requirements.
- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.
- The library and program now also build against the project container and the languages of EH3D-COMMON; the third-party notices list the crates that brings.

## [0.1.0] - Records of laboratory tests and one lint block

### Changed

- Documentation: the At a glance table and the tests badge count the Rust tests together with the base tests, the stack names Rust, and the quick start, testing and build sections describe the Rust code (including that EH3D-COMMON must be cloned beside the repository)

- The requirement row of the project status in the eight READMEs gives the numbers of the register of requirements (implemented, prototype and planned).

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- **A section of its own for the records of laboratory tests:** a passport may have `records`, a list of the data file and the SHA-256 of each record that it cites; the section is optional and is not written when it is empty, so a passport without records keeps its bytes, its hash and its seal, and an older passport is read as before. Records are sorted like the other sections, a bad hash, an unsafe name or a record listed twice is a finding, and the comparison of two passports says which record was added, removed or changed. 6 new tests.

## [0.0.9] - Files are read with their size limit held, and a result that cannot be written is told

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The checked output, the text of a file printed on one line and the bounded read of an input file come from the shared command kit:** `eh3d-cli-kit` of EH3D-COMMON holds what the command line carried as its own copy; the exit codes are the convention of the whole suite and do not change: 0 done, 1 a check that did not pass, 2 a wrong use or an input that cannot be used.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

- **An optional seal for a passport (`seal`, `verify-seal`):** `seal` prints a small JSON file with the SHA-256 of the canonical passport and an HMAC-SHA256 of it (with a fixed text in front, so the seal cannot be taken for another use of the same key) made with the key of a file; `verify-seal` says whether the passport is the one that was sealed (exit 0), was changed after it was sealed or is the seal of another passport (exit 1), or was sealed with another key or has a forged keyed hash (exit 1). The same passport in another order of its sections has the same seal. It is a shared secret and not a signature with a public key. The key is the text of the file without its line end, between `min_key_bytes` (16 by default) and `max_key_bytes` (1024) bytes, and it is never printed, not even in an error. Nothing requires a seal: a passport without one is as valid as before. The algorithm is checked against the published test vectors.
- **19 more tests** of the Rust code for the above, among them a seeded campaign in which a seal never verifies with another key or another passport, the change of every one of the 64 characters of the keyed hash and of every byte of the key, and the refusal of a seal file with an algorithm, a hash or a field that is not the expected one. Written on a branch and run on one computer only (`cargo clippy -D warnings` and `cargo test`).

## [0.0.8] - Files are read with their size limit held, and a result that cannot be written is told

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **A result that cannot be written ends with the exit code 2:** an error writing the result (a full disk, a closed pipe) was ignored and the program ended with 0 and a JSON cut short; every write and the flush at the end are now checked.
- **An input file is read with its size limit held while it is read:** only a regular file is read (a device or a named pipe is refused) and a file that grows past `max_file_bytes` after its size was looked at is refused instead of being read whole.
- **4 more tests** of the Rust code, for the above.

- **The rule for a safe path is the one of the suite:** the checks of this repository for a path (a device name, a part that ends in a dot or a space, a character that no name may hold, a control character, a drive, a backslash, an empty, `.` or `..` part) are replaced by `eh3d-safepath` from EH3D-COMMON, built next to this repository like the other siblings. Nothing that was refused is taken now: a path of more than 1024 bytes, or a part of more than 255, is refused too. 2 more tests of the Rust code compare the shared rule with the old one on a list of awkward paths.

## [0.0.7] - Reserved Windows names are not safe paths and files with a byte order mark are read

- **The test count in the README is the current one:** the README in the eight languages says 70 tests of the Rust code, as the status page does; the translations have no native review.
- **A path that Windows reads as something else is not a safe path:** the name of a device (`NUL`, `CON`, `AUX`, `PRN`, `COM1` to `COM9`, `LPT1` to `LPT9`, in any case and with any extension), a part that ends in a dot or a space, and the characters `< > " | ? *` or a control character. Such a path in a passport is reported and never read, and `hashfiles` refuses it, so a passport made on one system cannot open a device or point to the same file as another path on another.
- **A passport or a settings file saved with a byte order mark is read:** editors of Windows put the mark at the start of a UTF-8 file and it was refused.
- **The settings refuse `max_file_bytes = 0`:** a limit of zero bytes would refuse every passport.
- **10 more tests** of the Rust code: the device names and the other names, a passport with a device name through `verify` and `hashfiles`, the byte order mark, text that is only spaces or cut inside a letter, a file at exactly the limit, a directory or a file that is not text as input, and the numbers of the settings.

## [0.0.6] - A passport with nothing to verify no longer passes and duplicates are reported

- **`verify` no longer succeeds when there is nothing to verify:** a passport without inputs or outputs gave "0 findings" and exit code 0 without reading a single file. It is now refused as unusable input.
- **A check listed twice is a duplicate:** two checks of the same name, one failed and one passed, gave no finding.
- **2 more tests** of the Rust code, for the above.
- **A name read from a file can no longer forge a line of the output:** line breaks and control characters in the findings, the differences of `compare` and the error messages are printed as spaces. What is compared, hashed and the exit codes do not change.
- **1 more test** of the Rust code, for the above.

## [0.0.5] - Safer file hashing and verification, and many more tests

- **A folder that is a symbolic link is refused too:** `reject_symlinks` only looked at the file itself, so a folder of the project that is a link let `hashfiles` and `verify` read files outside the project. Both now refuse it unless the setting is off.
- **The same content has the same hash when a name or a path appears twice:** the sections were sorted by the name or the path alone, so two entries that shared it kept the order they were written in and gave another hash. Every field now takes part in the order; passports without repeated entries keep their hash.
- **A JSON array is no longer read as a passport:** only an object is.
- **12 more tests** of the Rust code: seeded shuffles, a passport cut at every place, the limit of entries in every section, a file longer than one block and the usage of the command line.
- **More tests, for the shared tools of the base and for the passport:** `tools/test_shared_tools.py` adds 65 tests that run the lessons linter, the workflow check, the CHANGELOG check of a pull request and the banner check on small inputs made by the test itself (findings, baselines, exit codes and the shape of what they print). The Rust code gets 12 more: what is and is not a SHA-256 and a safe path, a canonical passport made canonical again does not change, a passport written and read again keeps its bytes and its hash, a text that is not a passport (empty, a byte order mark, a section of the wrong type) is an error and never a panic, the most entries of a section is read and one more is not, and the comparison names a removed tool, a changed verdict or a changed report and swaps the added and the removed when it is read the other way.
- **The register of requirements names a test for each row:** `docs/REQUIREMENTS.md` has one row for each capability with an identifier (`PPAS-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence (simulator, host-test or none), the test that shows it and its limits; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. `docs/SCOPE.md`, `docs/STATUS.md` and `docs/NOT_YET.md` are rewritten to the same shape and the eight READMEs link the five documents.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.4] - Hashing that stops at its limit, symbolic links left alone and a fuller comparison of passports

- **A test fixes the known value of the hash of a fixed passport:** until now the tests compared two calculations of the same code, so an accidental change of the order of the fields or of the way the content is written would have changed every hash that was ever quoted without a test failing. The test writes the expected hash of a fixed case.

- **The threat model says what the code already does:** the rows of `docs/THREAT_MODEL.md` that have a mitigation in the code and a test for it are marked `partial` and name the tests and what is still not covered; the rows without either stay `planned`.

- **A file that is a symbolic link is not hashed by default:** the new setting `reject_symlinks` (on by default) makes `hash_file`, `hashfiles` and `verify` refuse a file that is a symbolic link, because the link could point outside the folder of the project; `reject_symlinks = off` follows links as before. A test covers both (on systems that have links).
- **The hash of a file stops at the limit of bytes while it reads:** besides looking at the size first, the reading counts what it takes and refuses a file that grows, or a pipe or a device that says it is empty, once it passes `max_hashed_bytes`.

- **The count of Rust tests in the README and in the status page is the real one.**

- **`compare` also compares the checks, the limitations, the pending decisions, the project and the date:** two passports that differed only in a check (a verdict or the hash of its report), a limitation, a pending decision, the project name or the date compared as equal and the command exited with 0. They are now listed one line each, and a passport whose content differs in any other way is reported as `other content changed`. Tested for each section.

- **A simulated project folder (`sim`):** a host twin that makes the files of a folder from a seed, writes them, breaks one on purpose (missing, one bit flipped, cut, grown, or replaced by a folder) and writes it back, so `verify` can be tried on every failure and its recovery with no real project; the same seed always gives the same files, faults and findings. Six new tests cover each fault, a seeded campaign repeated 25 times, the limit of the size to hash and the unsafe path. It has only run on a computer: no real project folder, drive failure or file-system error has been seen.

## [0.0.3] - Shared validation tools, a split CI and a pinned Rust toolchain

- **A picture of the command line in the README:** `images/screens/project-passport-01-cli.png` shows `hashfiles`, `check` on a good passport and `verify` finding a file that changed, taken from the built program; it is shown in the eight READMEs.
- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches Markdown files or pictures, so a change of the documentation no longer builds the code on two systems, and they keep a cache of the build. The names of the jobs are the same.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.

## [0.0.2] - First release: the library, the command line, the stable error codes and the tests

- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.

- Add the library: the passport with its sections always written (tools and versions, input and output files with their SHA-256, results of the checks, limitations and pending decisions), the canonical order and hash, the comparison with the files of a folder and the comparison of two passports.
- Report, with stable codes `PHOENIX-PASS-001` to `PHOENIX-PASS-006`: bad hashes, unsafe paths, duplicates, tools without a version, files whose content changed and files that are missing.
- Add the command line (`check`, `verify`, `hash`, `compare`, `hashfiles`) and a settings file. Run format, lints and tests of the Rust code on Linux and Windows in the CI.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.1] - The base of the repository

- **The base that every repository of the suite has:** the manifest, the README files in eight languages, this changelog, the CI workflow, the issue and pull-request templates, and the shared checks of EH3D-DOCS (the repository check and the drawers of the two README pictures).
- **A planned project, described honestly:** the scope, the requirements (all planned), the relations with other repositories, the threat model, the decisions that apply and the rules for writing code are in `docs/`; there is no code yet.
