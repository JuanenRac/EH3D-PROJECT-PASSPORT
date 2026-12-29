# EH3D-PROJECT-PASSPORT: requirements

This register is the single source of the state of each capability: `STATUS.md` and the README files cite it and never state a state that it does not. A state is one of `planned`, `prototype`, `implemented` and `validated`. `validated` means that a person has run the capability on a real machine and the evidence of the manifest says `bench` or `field`; nothing here is validated, because the only real project files it has read are the two that PHOENIX-CAD wrote from its own example for the tests, and it has read no real manufacturing files.

The register has 34 requirements: 28 implemented, 6 prototype, 0 planned and 0 validated. By progress: 28 done, 6 partial, 0 pending and 0 blocked. High coverage is not proof of correctness, so each row says how it is checked: the test that names it, and what it shows.

## How to read the register

* **ID:** `PPAS-NNN`, never reused and never renumbered; a new capability takes the next number.
* **State:** `implemented` is code that is complete and tested on a computer, `prototype` is part of the capability, `planned` is not written.
* **Progress:** `done`, `partial`, `pending` (can be written without hardware) or `blocked` (waits for hardware or for another program of the suite).
* **Evidence:** `simulator` when the test runs against a seeded simulated project folder whose files are broken on purpose, `host-test` when it checks a calculation, a reader or a screen-less piece, `none` when nothing is written yet.
* **Test:** the acceptance criterion: `file::name` is the test `name` of `tests/file.rs` (`src/file::name` is a test inside `src/file.rs`), which must exist. For a capability that is not written the cell says `planned:` and the name of the test that will show it; the day that test exists, the row must change.
* **Limits:** what is not done or not proven; a row that is `partial` or `blocked` always says it.

The check is `tests/reqs.rs`: it reads this table, finds each test and fails when a state, a test or a count does not agree.

## The passport

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| PPAS-001 | Build a passport from a project and its history. | prototype | partial | host-test | `suite_project::the_passport_of_a_real_project_records_its_program_and_verifies_until_the_project_changes` | `from-project` takes the programs and versions, the content hash of each branch and the check of the reader from a `.eh3d` project; the history, the files of the folder, the profiles and the components are not taken. |
| PPAS-002 | Regenerating the report of an older revision gives the same result. | prototype | partial | host-test | `src/passport::the_same_content_in_another_order_has_the_same_hash_and_bytes` | The canonical content (sections sorted) gives the same bytes and the same hash; the regeneration of a report needs the checks themselves, which are not here. |
| PPAS-003 | The passport allows the manufacturing files to be rebuilt. | prototype | partial | host-test | `src/passport::verify_finds_the_files_that_changed_or_are_missing_and_never_writes` | `verify` finds the files of a folder that are missing or changed against the recorded hashes; it does not rebuild the files. |
| PPAS-004 | Record the content hash of exported packages. | prototype | partial | host-test | `src/cli::hashfiles_then_check_verify_hash_and_compare` | A package is hashed like any other file (SHA-256 in 64 lower-case hexadecimal digits); the container rule itself belongs to EH3D-COMMON. |
| PPAS-005 | Optional seal: a sealed passport verifies and a modified one does not. | prototype | partial | host-test | `src/seal::a_modified_passport_does_not_verify` | The `seal` and `verify-seal` commands make and check an HMAC-SHA256 of the hash of the canonical passport with the key of a file (never printed, within the length bounds of the settings), checked against the published test vectors of the algorithm. It is a shared secret and not a signature with a public key, so it shows nothing to anybody who does not hold the key; the policy for the keys and a public-key signature are not decided, and nothing requires a seal. |
| PPAS-006 | State the limitations and the pending decisions explicitly. | prototype | partial | host-test | `src/passport::every_section_is_required_and_unknown_fields_are_refused` | A missing section is an error when reading and an empty one is written as empty; the text of a limitation or a pending decision is not interpreted. |
| PPAS-007 | The limitations, the pending decisions, the project and the date are compared too. | implemented | done | host-test | `src/passport::checks_limitations_pending_project_and_date_are_compared_too` | - |
| PPAS-008 | The hash of a fixed passport is a known value, so a change of the format cannot go unnoticed. | implemented | done | host-test | `src/passport::the_hash_of_a_fixed_passport_is_the_known_one` | - |
| PPAS-009 | Bad hashes, unsafe paths, duplicates and missing tool versions are findings. | implemented | done | host-test | `src/passport::bad_hashes_paths_duplicates_and_missing_versions_are_flagged` | - |
| PPAS-010 | Two passports are compared line by line in a fixed order. | implemented | done | host-test | `src/passport::two_passports_are_compared_line_by_line_in_a_fixed_order` | - |

## The files and the limits

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| PPAS-011 | A symbolic link is refused unless the settings follow links. | implemented | done | host-test | `src/passport::a_symbolic_link_is_refused_unless_the_settings_follow_links` | - |
| PPAS-012 | Hashing files refuses unsafe paths and big files. | implemented | done | host-test | `src/passport::hashing_files_refuses_unsafe_paths_and_big_files` | - |
| PPAS-013 | A reader that never ends stops at the limit. | implemented | done | host-test | `src/passport::a_reader_that_never_ends_stops_at_the_limit` | - |
| PPAS-014 | The size limits of the passport apply. | implemented | done | host-test | `src/passport::the_size_limits_apply` | - |

## The command line and the settings

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| PPAS-015 | Bad input and bad arguments exit with 2. | implemented | done | host-test | `src/cli::bad_input_and_bad_arguments_exit_2` | - |
| PPAS-016 | A settings file changes the rule about tool versions. | implemented | done | host-test | `src/cli::a_settings_file_changes_the_rule_about_tool_versions` | - |
| PPAS-017 | The defaults are conservative and a bad line of the settings is refused. | implemented | done | host-test | `src/config::lines_change_values_and_bad_lines_are_refused` | - |

## Simulation of a project folder

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| PPAS-018 | A seeded folder is the same for the same seed, and a folder just written verifies clean. | implemented | done | simulator | `src/lib::the_same_seed_gives_the_same_folder_and_another_seed_a_different_one` | The folder is made by the twin, not exported by a real project. |
| PPAS-019 | Each fault gives its own finding and the repair brings the folder back. | implemented | done | simulator | `src/lib::each_fault_gives_its_own_finding_and_the_repair_brings_the_folder_back` | - |
| PPAS-020 | A seeded campaign finds exactly the files it broke and repeats exactly. | implemented | done | simulator | `src/lib::a_seeded_campaign_finds_exactly_the_files_it_broke_and_repeats_exactly` | - |
| PPAS-021 | A file over the limit stops verify with an error and the default limit recovers. | implemented | done | simulator | `src/lib::a_file_over_the_limit_stops_verify_with_an_error_and_the_default_limit_recovers` | - |
| PPAS-022 | An unsafe path in the passport is reported and never read. | implemented | done | simulator | `src/lib::an_unsafe_path_in_the_passport_is_reported_and_never_read` | - |
| PPAS-023 | The passport cites the records of laboratory tests in a section of its own, which an older passport does not need. | implemented | done | host-test | `src/passport::a_passport_cites_the_records_of_laboratory_tests_in_a_section_of_its_own` | A record is cited by the name of its data file and the SHA-256 of the record; the section is not written when it is empty, so a passport without records keeps its bytes, its hash and its seal. Nothing here reads a record. |

## The project file of the suite

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| PPAS-024 | Verifying tells which branch of the project changed, is missing or was not recorded, and whether it is another project. | implemented | done | host-test | `suite_project::a_branch_too_many_or_too_few_and_another_project_are_told` | - |
| PPAS-025 | A project that is missing or broken is a finding, and an unsafe path is never read. | implemented | done | host-test | `suite_project::a_project_that_is_missing_or_broken_is_a_finding_and_an_unsafe_path_is_never_read` | - |
| PPAS-026 | The passport of a project is written, read and verified from the command line. | implemented | done | host-test | `suite_project::a_passport_of_a_project_is_written_read_and_verified_from_the_command_line` | - |
| PPAS-027 | The command line speaks the eight languages of the suite. | implemented | done | host-test | `suite_project::the_command_line_speaks_the_eight_languages` | - |
| PPAS-028 | The history and the reports of the checks of the other programs are recorded by their hash with their verdict; a history that does not chain is refused and a check of another revision is pending. | implemented | done | host-test | `flow::a_report_of_an_earlier_revision_is_pending_and_an_edited_history_is_refused` | - |
| PPAS-029 | The example of the flow between the programs gives the same passport, which verifies until a recorded file changes. | implemented | done | host-test | `flow::the_passport_records_what_the_other_programs_wrote_and_tells_what_changed_later` | - |
| PPAS-030 | The components and chips that the branches of a project state are listed once and in order in its passport. | implemented | done | host-test | `parts::the_components_a_project_states_are_listed_once_and_in_order` | - |
| PPAS-031 | A list of components that cannot be read is written as a limitation and nothing is guessed. | implemented | done | host-test | `parts::a_list_of_components_that_cannot_be_read_is_told_and_nothing_is_guessed` | - |
| PPAS-032 | A passport with no component and no citation writes neither section. | implemented | done | host-test | `parts::a_project_with_no_list_and_no_citation_writes_neither_section` | - |
| PPAS-033 | Several citations of profiles are recorded from the command line and a changed one is told by the comparison. | implemented | done | host-test | `parts::several_citations_are_recorded_from_the_command_line_and_compared` | - |
| PPAS-034 | A citation that cannot be trusted refuses the whole passport. | implemented | done | host-test | `parts::a_citation_that_cannot_be_trusted_refuses_the_whole_passport` | - |
