# STOREVAL1

Basis fed33e8, Kandidat 93d5e21. Der zählende Writer ersetzt sechs Verwendungen des erzeugten Strings. Den Inhalt für neue oder geänderte Einträge schreibt weiterhin der kodierende Weg. Der Sink sieht ausschließlich die UTF-8-Ausgabe von serde_json. Auch ein fremdes StorageBackend durchläuft die Größen- und Inhaltsprüfungen in read_snapshot.

DHAT, pro Aufruf auf einem neu vorbereiteten Bestand mit 256 Einträgen. A und A2 liefern für alle drei Größen dieselben Werte. Die letzte Spalte enthält den Spitzenheap innerhalb der Zählung.

| Aufruf | Allokationen A → B | Angeforderte Bytes A → B | Spitze in Bytes A → B |
|---|---:|---:|---:|
| read_snapshot, MemoryStore | 9.526 → 5.430 | 2.242.732 → 1.198.252 | 354.604 → 354.540 |
| read_snapshot, SqliteStore | 10.047 → 5.951 | 2.401.845 → 1.357.365 | 355.225 → 355.161 |
| DiskIndex::page | 7.179 → 5.131 | 1.691.820 → 1.169.580 | 352.731 → 352.667 |
| DiskIndex::integrity_check | 7.685 → 5.637 | 1.913.070 → 1.390.830 | 3.559 → 3.495 |

Die drei Exporte liefern jeweils 157.331 identische Bytes auf A, A2 und B. Die Integritätsprüfung liefert auf allen drei Armen Erfolg. Programm, Aufruf, Commit-IDs, Zählwerte und Ausgaben stehen in zaehlung.sh, probe.rs und der in serie.log genannten Serie. Dort bestätigt beleg-dhat.sha256 alle 15 Rohdateien.

Die Fehlervariante räumt dem zählenden Writer ein zusätzliches Byte ein. Die 15 vorherigen Tests bestanden. Der neue Test scheitert an der erwarteten Grenze für einen fremden Backend-Eintrag (tests/storage.rs:365). Nach der Rücknahme ist das Diff leer, alle 16 Storage-Tests bestehen. Logs rot-alt.log, rot-neu.log und green.log.

Auf fed33e8, der zweiten Basiskopie und 93d5e21 ergab fehlervergleich.sh dieselben sieben Zeilen einschließlich der vollständigen Debug- und Anzeigetexte. errors-{A,A2,B}.txt haben SHA-256 f08710e6ae3620b8bd8156b4faac111278a723d555f16151f78d4fcd07e5d728. Reihenfolge bei mehreren Fehlern: ID, Text, Metadaten, kodierter Eintrag, Backend-Seitengröße, Gesamtgröße. Mit exaktem Limit werden auch Unicode, Nullzeichen, Anführungszeichen und Backslash als dieselben Bytes zurückgegeben.

quick --candidate: 20261203T201409Z-e32af453. Acht Bereiche ausgeführt, alle bestanden, einschließlich Clippy für Standard- und alle Features. Die Miri-Gruppe input bestand sechs Tests in 43,99 s Interpreterzeit. Der Storage-Integrationstest gehört zum nativen Lauf.

Rebase auf 89811ed als 252df30. Gegenüber 93d5e21 sind src/storage.rs, src/snapshots.rs, src/disk_index.rs und tests/storage.rs inhaltlich identisch. Die DHAT-Serie und die Rotprobe oben stammen vom vorherigen Kopf. BoundedWriter und Write sind auf dem 0.6.13-Stand ohne Feature-Bedingung verfügbar. serialize_into verwendet Self::new. Der Diff gegen 89811ed ergänzt in src/input.rs ausschließlich storage bei serialize und serialized_len. Die vier Clippy-Läufe ohne Features, nur storage, nur web und mit allen Features liegen in rebase-252df30. Jeder Lauf umfasst alle Targets und behandelt Warnungen als Fehler.

Quick auf 252df30: Lauf 20261203T205255Z-b82a234a mit neuem Status, acht reguläre Bereiche ausgeführt, acht bestanden, null wiederverwendet. Der deterministische Seed-Replay gehört zur Testsuite. Der gesonderte fuzz-knowledge/short-Lauf für Änderungen an src/input.rs ist wegen der laufenden Tiefenkette ausgesetzt.
