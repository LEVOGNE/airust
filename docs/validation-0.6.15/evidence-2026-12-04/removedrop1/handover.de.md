# REMOVEDROP1

Basis 6c8cfafd6f8d27b0f42aac93b3302ba966999f63, Kandidat b2f2f9706b22d6ee38667182b6c78a7036bd7eaf.

Die Spalten enthalten je Operation Allokationen / angeforderte Bytes / Spitzenheap in Bytes / Kopien alter Einträge für den Rückgabewert. DHAT und der Zähler laufen nur während des untersuchten Aufrufs. Alle drei Arme stammen aus getrennten Git-Archiven und haben eigene Zielordner.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| plain-embedding-embedded | 21 / 5379 / 4292 / 0 | 21 / 5379 / 4292 / 0 | 21 / 5379 / 4292 / 0 |
| plain-embedding-remove | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| plain-embedding-replace | 24 / 5634 / 4292 / 0 | 24 / 5634 / 4292 / 0 | 24 / 5634 / 4292 / 0 |
| plain-lexical | 890 / 80408 / 60576 / 0 | 890 / 80408 / 60576 / 0 | 890 / 80408 / 60493 / 0 |
| plain-public-remove | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| plain-public-replace | 17 / 5323 / 4292 / 0 | 17 / 5323 / 4292 / 0 | 17 / 5323 / 4292 / 0 |
| plain-semantic | 909 / 82347 / 60576 / 0 | 909 / 82347 / 60576 / 0 | 909 / 82347 / 60493 / 0 |
| plain-text-remove | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| plain-text-replace | 25 / 5978 / 4292 / 0 | 25 / 5978 / 4292 / 0 | 25 / 5978 / 4292 / 0 |
| plain-version-exclusive-remove | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 |
| plain-version-exclusive-replace | 29 / 29408 / 18674 / 0 | 29 / 29408 / 18674 / 0 | 29 / 29408 / 18674 / 0 |
| plain-version-sister-invalid | 3 / 3 / 3 / 0 | 3 / 3 / 3 / 0 | 3 / 3 / 3 / 0 |
| plain-version-sister-remove | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 |
| plain-version-sister-replace | 29 / 29408 / 18674 / 0 | 29 / 29408 / 18674 / 0 | 29 / 29408 / 18674 / 0 |
| plain-version-sister-restore | 27 / 25824 / 18673 / 0 | 27 / 25824 / 18673 / 0 | 27 / 25824 / 18673 / 0 |
| plain-version-sister-tombstone | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 |
| shared-embedding-embedded | 37 / 10708 / 8016 / 1 | 37 / 10708 / 8016 / 1 | 37 / 10708 / 8016 / 1 |
| shared-embedding-remove | 13 / 5161 / 4289 / 1 | 13 / 5161 / 4289 / 1 | 13 / 5161 / 4289 / 1 |
| shared-embedding-replace | 40 / 10963 / 8240 / 1 | 40 / 10963 / 8240 / 1 | 40 / 10963 / 8240 / 1 |
| shared-lexical | 130 / 36536 / 16369 / 4 | 130 / 36536 / 16369 / 4 | 102 / 19380 / 12227 / 0 |
| shared-public-remove | 13 / 5161 / 4289 / 1 | 13 / 5161 / 4289 / 1 | 13 / 5161 / 4289 / 1 |
| shared-public-replace | 33 / 10652 / 7961 / 1 | 33 / 10652 / 7961 / 1 | 33 / 10652 / 7961 / 1 |
| shared-semantic | 150 / 38451 / 16824 / 4 | 150 / 38451 / 16824 / 4 | 122 / 21295 / 12834 / 0 |
| shared-text-remove | 15 / 5481 / 4289 / 1 | 15 / 5481 / 4289 / 1 | 15 / 5481 / 4289 / 1 |
| shared-text-replace | 44 / 11667 / 8053 / 1 | 44 / 11667 / 8053 / 1 | 44 / 11667 / 8053 / 1 |
| shared-version-exclusive-remove | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 | 3 / 98 / 98 / 0 |
| shared-version-exclusive-replace | 33 / 29616 / 18674 / 0 | 33 / 29616 / 18674 / 0 | 33 / 29616 / 18674 / 0 |
| shared-version-sister-invalid | 3 / 3 / 3 / 0 | 3 / 3 / 3 / 0 | 3 / 3 / 3 / 0 |
| shared-version-sister-remove | 16 / 3479 / 2509 / 1 | 16 / 3479 / 2509 / 1 | 9 / 970 / 320 / 0 |
| shared-version-sister-replace | 46 / 32997 / 18674 / 1 | 46 / 32997 / 18674 / 1 | 39 / 30488 / 18674 / 0 |
| shared-version-sister-restore | 44 / 29413 / 18673 / 1 | 44 / 29413 / 18673 / 1 | 37 / 26904 / 18673 / 0 |
| shared-version-sister-tombstone | 16 / 3479 / 2509 / 1 | 16 / 3479 / 2509 / 1 | 9 / 970 / 320 / 0 |

Ohne shared-index sind Allokationszahl und angeforderte Bytes in jeder Zelle gleich. Beim lexikalischen und semantischen Dataset fällt die Spitze um 83 Bytes. Der verworfene Eintrag wird im gemeinsamen Löschweg direkt freigegeben.

Alle 32 Ausgaben sind zwischen A, A2 und B bytegleich. Die Fälle decken lebende historische Fassungen und Tombstones, Journal, Fehler, Textindex, Vektorwerte, Stand vor und nach Veröffentlichung, Snapshot-Statistik und Veröffentlichungskonflikt ab. Jeder DatasetManager bekommt produktgemäß eine zufällige Identität. Innerhalb jedes Arms ist die Identität vor und nach Veröffentlichung ausdrücklich gleich. Zwischen den Armen werden Namensraum und Generation verglichen. Die drei öffentlichen Indexarten liefern den vollständigen alten Eintrag.

Der öffentliche neue Versionierungstest besteht auf der Basis in beiden Feature-Konfigurationen. Der private Test für Discard setzt den neuen internen Weg voraus.

Rotprobe in eigener Kopie mit eigenem Target. Die Mutation ignoriert die Entscheidung zum Verwerfen nach der Bereinigung. Vier bisherige Einzeltests bestanden auf der Mutation mit shared-index:

- index::optimization_tests::remove_then_replace_in_sister_preserves_groups_postings_and_scores
- all_views_publish_together_and_older_readers_keep_a_complete_snapshot
- stale_and_cross_dataset_preparations_fail_and_manager_clones_share_state
- stale_writes_and_invalid_inputs_leave_every_observable_state_unchanged

Der neue Test discarded_removals_clean_groups_and_preserve_the_sister scheitert an der unerwarteten Rückgabe beim Ersetzen. Exit 101. Nach Rücknahme ist der Quelldiff leer. Beide neuen Tests bestehen auf dem Kandidaten jeweils ohne und mit shared-index.

Quick --candidate 20261204T054501Z-b8a64442 ist auf b2f2f970 grün.
Ausgeführt wurden fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, concurrency/short, fuzz-lexical/short, fuzz-memory/short.
Übernommen wurden contracts/default, controller/default, pdf-backend/default.
test-default/default bestand mit 277 Tests, 0 ignoriert.
test-all/default bestand mit 1068 Tests, 3 ignoriert.
concurrency/short bestand mit 104 Tests, 2 ignoriert.
fuzz-lexical/short führte 974 Eingaben aus und hinterließ 0 Artefakte.
fuzz-memory/short führte 51261 Eingaben aus und hinterließ 0 Artefakte.
Im Quick zurückgestellt waren miri-memory/deep, miri-index/deep, miri-core/deep, miri-core-heavy/deep, miri-stability-state/deep.

Die Miri-Gruppe index bestand mit 43 Tests in 970.7 Sekunden einschließlich Build.
Die Miri-Gruppe memory bestand mit 17 Tests in 668.0 Sekunden einschließlich Build.
Den als schwer markierten Test für 100.000 und 150.000 Memory-Einträge ignoriert die Suite planmäßig. Die vier nativen Kontrollen jeder Gruppe stehen in miri/report.json.
