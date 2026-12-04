# VERSAMETEXT1

Basis ead6d65171d24031bda3761ee02bfd3ae594e423, Kandidat b49b9aec86ef9445ec0be862f53f895f1f4ddfe7.

Jede Tabellenzelle enthält Allokationen / angeforderte Bytes / Spitzenheap in Bytes / Normalisierungen / Tokenisierungen / Aufbauten des Postings-Eintrags. Im Messfenster liegt nur upsert, restore bzw. remember. Historie, Rangfolge und Rohbytes werden außerhalb des Fensters erfasst. Kontrolliert werden die vollständigen JSON-Ausgaben beider Indexstände bzw. beider Memory-Stores einschließlich ihrer inneren Versionierung, Indexstatistik, BM25- und TF-IDF-Treffer mit Metadaten und Score-Bits. Der Fall short-wide verwendet ein Wort, 256 Zahlen in den Metadaten und deaktiviertes Journal.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| plain-changed-text-sister | 21 / 2594 / 2379 / 1 / 1 / 1 | 21 / 2594 / 2379 / 1 / 1 / 1 | 21 / 2594 / 2379 / 1 / 1 / 1 |
| plain-invalid-conflict-sister | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 |
| plain-memory-changed-text | 27 / 2838 / 2622 / 1 / 1 / 1 | 27 / 2838 / 2622 / 1 / 1 / 1 | 27 / 2838 / 2622 / 1 / 1 / 1 |
| plain-memory-invalid | 1 / 192 / 192 / 0 / 0 / 0 | 1 / 192 / 192 / 0 / 0 / 0 | 1 / 192 / 192 / 0 / 0 / 0 |
| plain-memory-metadata | 99 / 36596 / 27913 / 1 / 1 / 1 | 99 / 36596 / 27913 / 1 / 1 / 1 | 16 / 1880 / 1433 / 1 / 0 / 0 |
| plain-memory-same | 99 / 36596 / 27913 / 1 / 1 / 1 | 99 / 36596 / 27913 / 1 / 1 / 1 | 16 / 1880 / 1433 / 1 / 0 / 0 |
| plain-metadata-exclusive | 93 / 36352 / 27670 / 1 / 1 / 1 | 93 / 36352 / 27670 / 1 / 1 / 1 | 10 / 1636 / 1190 / 1 / 0 / 0 |
| plain-metadata-sister | 93 / 36352 / 27670 / 1 / 1 / 1 | 93 / 36352 / 27670 / 1 / 1 / 1 | 10 / 1636 / 1190 / 1 / 0 / 0 |
| plain-new-id-sister | 20 / 7258 / 5577 / 1 / 1 / 1 | 20 / 7258 / 5577 / 1 / 1 / 1 | 20 / 7258 / 5577 / 1 / 1 / 1 |
| plain-recreate-sister | 159 / 37936 / 29254 / 1 / 1 / 1 | 159 / 37936 / 29254 / 1 / 1 / 1 | 159 / 37936 / 29254 / 1 / 1 / 1 |
| plain-restore-changed-text-sister | 164 / 39004 / 30322 / 1 / 1 / 1 | 164 / 39004 / 30322 / 1 / 1 / 1 | 164 / 39004 / 30322 / 1 / 1 / 1 |
| plain-restore-metadata-sister | 99 / 37444 / 28762 / 1 / 1 / 1 | 99 / 37444 / 28762 / 1 / 1 / 1 | 16 / 2728 / 2282 / 1 / 0 / 0 |
| plain-restore-tombstone-sister | 3 / 98 / 98 / 0 / 0 / 0 | 3 / 98 / 98 / 0 / 0 / 0 | 3 / 98 / 98 / 0 / 0 / 0 |
| plain-restore-unavailable-conflict-sister | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 |
| plain-restore-unavailable-sister | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 |
| plain-same-conflict-sister | 2 / 447 / 447 / 1 / 0 / 0 | 2 / 447 / 447 / 1 / 0 / 0 | 2 / 447 / 447 / 1 / 0 / 0 |
| plain-same-exclusive | 93 / 36352 / 27670 / 1 / 1 / 1 | 93 / 36352 / 27670 / 1 / 1 / 1 | 10 / 1636 / 1190 / 1 / 0 / 0 |
| plain-same-sister | 93 / 36352 / 27670 / 1 / 1 / 1 | 93 / 36352 / 27670 / 1 / 1 / 1 | 10 / 1636 / 1190 / 1 / 0 / 0 |
| plain-same-sister-nohistory | 86 / 35259 / 26577 / 1 / 1 / 1 | 86 / 35259 / 26577 / 1 / 1 / 1 | 3 / 543 / 447 / 1 / 0 / 0 |
| plain-short-wide-sister-nohistory | 10 / 1105 / 1077 / 1 / 1 / 1 | 10 / 1105 / 1077 / 1 / 1 / 1 | 3 / 101 / 97 / 1 / 0 / 0 |
| shared-changed-text-sister | 160 / 24194 / 2627 / 1 / 1 / 1 | 160 / 24194 / 2627 / 1 / 1 / 1 | 160 / 24194 / 2627 / 1 / 1 / 1 |
| shared-invalid-conflict-sister | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 |
| shared-memory-changed-text | 166 / 24438 / 2870 / 1 / 1 / 1 | 166 / 24438 / 2870 / 1 / 1 / 1 | 166 / 24438 / 2870 / 1 / 1 / 1 |
| shared-memory-invalid | 1 / 192 / 192 / 0 / 0 / 0 | 1 / 192 / 192 / 0 / 0 / 0 | 1 / 192 / 192 / 0 / 0 / 0 |
| shared-memory-metadata | 301 / 56748 / 28697 / 1 / 1 / 1 | 301 / 56748 / 28697 / 1 / 1 / 1 | 24 / 4088 / 3641 / 1 / 0 / 0 |
| shared-memory-same | 301 / 56748 / 28697 / 1 / 1 / 1 | 301 / 56748 / 28697 / 1 / 1 / 1 | 24 / 4088 / 3641 / 1 / 0 / 0 |
| shared-metadata-exclusive | 161 / 35152 / 28454 / 1 / 1 / 1 | 161 / 35152 / 28454 / 1 / 1 / 1 | 10 / 1636 / 1190 / 1 / 0 / 0 |
| shared-metadata-sister | 295 / 56504 / 28454 / 1 / 1 / 1 | 295 / 56504 / 28454 / 1 / 1 / 1 | 18 / 3844 / 3398 / 1 / 0 / 0 |
| shared-new-id-sister | 155 / 28762 / 24780 / 1 / 1 / 1 | 155 / 28762 / 24780 / 1 / 1 / 1 | 155 / 28762 / 24780 / 1 / 1 / 1 |
| shared-recreate-sister | 227 / 36736 / 30038 / 1 / 1 / 1 | 227 / 36736 / 30038 / 1 / 1 / 1 | 227 / 36736 / 30038 / 1 / 1 / 1 |
| shared-restore-changed-text-sister | 240 / 38996 / 31106 / 1 / 1 / 1 | 240 / 38996 / 31106 / 1 / 1 / 1 | 240 / 38996 / 31106 / 1 / 1 / 1 |
| shared-restore-metadata-sister | 301 / 57596 / 29546 / 1 / 1 / 1 | 301 / 57596 / 29546 / 1 / 1 / 1 | 24 / 4936 / 4490 / 1 / 0 / 0 |
| shared-restore-tombstone-sister | 137 / 21450 / 320 / 0 / 0 / 0 | 137 / 21450 / 320 / 0 / 0 / 0 | 137 / 21450 / 320 / 0 / 0 / 0 |
| shared-restore-unavailable-conflict-sister | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 |
| shared-restore-unavailable-sister | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 | 1 / 1 / 1 / 0 / 0 / 0 |
| shared-same-conflict-sister | 2 / 447 / 447 / 1 / 0 / 0 | 2 / 447 / 447 / 1 / 0 / 0 | 2 / 447 / 447 / 1 / 0 / 0 |
| shared-same-exclusive | 161 / 35152 / 28454 / 1 / 1 / 1 | 161 / 35152 / 28454 / 1 / 1 / 1 | 10 / 1636 / 1190 / 1 / 0 / 0 |
| shared-same-sister | 295 / 56504 / 28454 / 1 / 1 / 1 | 295 / 56504 / 28454 / 1 / 1 / 1 | 18 / 3844 / 3398 / 1 / 0 / 0 |
| shared-same-sister-nohistory | 288 / 55411 / 27361 / 1 / 1 / 1 | 288 / 55411 / 27361 / 1 / 1 / 1 | 11 / 2751 / 2655 / 1 / 0 / 0 |
| shared-short-wide-sister-nohistory | 17 / 1825 / 1245 / 1 / 1 / 1 | 17 / 1825 / 1245 / 1 / 1 / 1 | 5 / 533 / 529 / 1 / 0 / 0 |

40 vollständige Ausgabevergleiche bytegleich. A und A2 identisch in allen sechs Zählern. Höhere Heap-Messwerte in B: keine.
Die DHAT-Rohdaten stammen von 8dd9722 / 68015dc. Gegen die neue Basis und den gerebasten Kandidaten ist der vollständige Git-Baum außerhalb von docs jeweils identisch. Miri und abschließender Quick liefen auf dem neuen Commit.
Die Rotprobe wurde auf dem gerebasten Commit wiederholt. Die älteren Rotproben-Logs stehen unter vor-rebase/.

Quick 20261204T090655Z-ed5613af auf b49b9aec bestanden. Ausgeführt wurden test-default/default, test-all/default, concurrency/short, fuzz-lexical/short, fuzz-memory/short. Übernommen wurden fmt/default, clippy-default/default, clippy-all/default, contracts/default, controller/default, pdf-backend/default.
test-default/default bestand mit 277 Tests, 0 ignoriert.
test-all/default bestand mit 1069 Tests, 3 ignoriert.
concurrency/short bestand mit 104 Tests, 2 ignoriert.
fuzz-lexical/short führte 974 Eingaben aus und hinterließ 0 Artefakte.
fuzz-memory/short führte 59436 Eingaben aus und hinterließ 0 Artefakte.

Die Mutation behandelt gewöhnliche Wertgleichheit als hinreichend und verwirft so beim Ersatz das neue Vorzeichen der Null. Der neue Test scheitert am vollständigen Eintrag. Der Test besteht auf Basis und nach Rücknahme ohne und mit shared-index. Der Rücknahmediff ist leer. Alte Versionierungstests auf der Mutation:
- a_tracked_id_limit_rejects_new_ids_and_changes_nothing
- change_labels_validate_unicode_controls_limits_and_optional_metadata
- comparisons_distinguish_text_metadata_and_entry_existence
- default_revision_tracking_retains_no_text_history_and_preserves_source_json
- deleting_and_recreating_ids_preserves_tombstone_conflict_checks
- global_history_quota_prunes_oldest_commits_and_never_invents_unrecorded_history
- importing_an_engine_moves_original_text_and_shares_bulk_change_metadata
- malformed_snapshots_and_standalone_records_cannot_bypass_invariants
- purging_deleted_heads_frees_their_ids_and_keeps_the_latest_change
- purging_through_the_safe_horizon_keeps_a_deletion_at_the_start_of_the_journal
- a_snapshot_written_within_its_limit_equals_to_json_and_one_byte_less_is_refused
- repeated_changes_serialization_and_restores_match_an_independent_current_state_map
- restores_create_new_revisions_for_live_and_deleted_states_with_distinct_metadata
- retained_index_keeps_entries_and_journal_across_replace_delete_and_restore
- revision_exhaustion_is_checked_before_writes_and_numeric_boundaries_are_explicit
- snapshot_sequences_preserve_head_order_tombstones_and_float_bytes
- source_ownership_history_and_tombstones_survive_versioned_json_and_generic_serde
- stale_writes_and_invalid_inputs_leave_every_observable_state_unchanged
- the_safe_purge_horizon_is_none_until_something_lies_before_the_journal
- two_concurrent_callers_with_the_same_expected_revision_have_one_winner
- versioned_snapshots_keep_metadata_floats_bit_for_bit
- purging_through_the_safe_horizon_keeps_every_journal_view
Miri index bestand mit 43 Tests in 966.9 Sekunden einschließlich Build. Die Gruppe benutzt ihre planmäßigen Ausschlüsse.
Miri memory bestand mit 17 Tests in 626.5 Sekunden einschließlich Build. Die Gruppe benutzt ihre planmäßigen Ausschlüsse.

Der neue Integrationstest lief zusätzlich einzeln unter Miri mit versioning und shared-index. Die reguläre Gruppe index aktiviert versioning nicht, die Gruppe memory läuft ohne shared-index. Der planmäßig ignorierte große Memory-Test ist in memory.log ausgewiesen.

Die erste Fassung 105fef9 griff auf den bestehenden Ersatzweg zurück. Dessen Metadatenvergleich erhöhte im Fall short-wide-sister-nohistory die Allokationszahl ohne shared-index von 10 auf 517 und mit shared-index von 17 auf 517. Die Belege liegen unter erstfassung/. Die endgültige Fassung übernimmt den validierten Eintrag vollständig. Bei einem lebenden Leser bleiben die alte Fassung und ihr Termbestand erhalten. Für die neue Fassung werden nur Analysedaten übernommen. Gewöhnliche Einfügungen benötigen keine zusätzliche Arc-Allokation.

MemoryStore bietet kein Clone an. Beim Aufruf von remember hielt das Labor den öffentlichen Klon von store.versioned(). Die Ausgabe enthält jeweils die vollständigen Bytes des MemoryStore vor und nach dem Aufruf sowie die vollständigen Bytes des gehaltenen Index.

Der Kandidaten-Quick 20261204T070541Z-24da3dc6 wurde auf Wunsch des Release-Threads wegen I/O-Last während test-default unterbrochen. Prozessstatus 1, Abbruch in gaps. Sein overall-Feld ist irreführend. Dieser Lauf zählt nicht als vollständiger Quick.
