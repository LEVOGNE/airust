# CTXEMPTY1 auf bfdc6d0

b2d729252752697983ec2575f0f3c82fa9a0da2d Short-circuit empty context requests before constructing a scope

Beide Einstiege erkennen ein leeres Budget vor dem Scope-Schnitt. Die leere Suchanfrage nimmt ebenfalls diesen Weg. Der Zähllauf verwendet zwei Scopes mit 128 gemeinsamen IDs und einem Metadatenwert mit 4.096 Nutzbytes. Die Spalte cloned_meta zählt nur kopierte UTF-8-Bytes des Schlüssels und seines String-Werts.

Die Vergleichsdatei enthält das vollständige serialisierte Bundle und die Zahl der Provider-Aufrufe als Signatur je Fall, einschließlich der Kontrolle mit nicht leerem Schnitt und des Metadatenkonflikts. Der Regressionstest bricht schon bei Konstruktion des Eingabe-Iterators ab, falls ein leerer Auftrag ihn anfasst.

## Vergleich auf Basis und Kandidat

Die neuen Verhaltenstests bestanden auch auf dem unveränderten Produktcode der Basis. Die Arbeitszählung unterscheidet die Implementierungen. zaehlung.tsv enthält die tatsächlichen Operationszahlen und SHA-256 der gleichen Ausgabesignaturen. A.diff und B.diff sind die vollständigen Patches für die beiden instrumentierten Laborkopien. laborquellen.tsv enthält die Quellprüfsummen. Sie lassen sich auf den genannten Ständen mit git apply reproduzieren.

- empty_bundle_preserves_every_field_and_does_not_open_inputs

Jede Fehlervariante wurde separat übersetzt und scheiterte am erwarteten Test. Der Diff steht neben dem jeweiligen Protokoll.

- rot.log — empty_bundle_preserves_every_field_and_does_not_open_inputs

## Ausführung

Für die Belege liefen cargo test --offline --locked --features context-assembly,provenance und die benannten Testfunktionen mit eigenem Labor-Target. Im unveränderten Basisarchiv liefen alle vier Vertragstests mit hnsw,execution,context-assembly,provenance. Fehlervarianten enthalten allein die in rot.diff bzw. rot2.diff gezeigte Änderung.

Die DHAT-Zählungen unter heap/ verwenden uninstrumentierten Produktcode. Zwei unabhängige Prozessstarts je Arm ergaben identische Zahlen. Gezählt wird ausschließlich der assemble- oder query-Aufruf auf dem vorbereiteten Bestand. blocks zählt Allokationen, total die angeforderten und peak die maximal gleichzeitig zusätzlich belegten Bytes.

quick --candidate 20261203T035651Z-9cb5a5cf mit separatem Zielordner und Kandidatenkopf. 8 Prüfbereiche ausgeführt, 0 übernommen, keine übersprungenen Bereiche und keine Lücken. Clippy für Standard und alle Features jeweils mit -D warnings bestanden. risiko.json enthält den zusätzlichen Abgleich der geänderten Pfade gegen die Testplan-Auslöser. Die neuen Integrationstests gehören zu keiner Gruppe von scripts/run_miri.py.

Alle Builds mit nice 19 und CARGO_BUILD_JOBS=4. Das Ergebnis beruht auf Zählungen und Gleichheitsprüfungen.

All-Features-Tests gemäß Runner: 1030 bestanden, 3 direkt als ignored ausgewiesen. Zwei Hilfstests laufen über ihre Elterntests. Der große Memory-Grenztest ist dem schweren Profil zugeordnet.

- test persistence::tests::crash_writer_child ... ignored, launched only by the parent crash-recovery test
- test reranking::process::tests::collected_elsewhere_inner ... ignored, runs only inside a_pool_replaces_an_idle_worker_that_was_collected_elsewhere
- test the_default_snapshot_limit_admits_100000_memory4_records_and_refuses_150000 ... ignored, heavy: about 30 s in a debug build; run with --ignored in a heavy group

## Angeforderter Speicher je Aufruf

| Fall | Allokationen A → B | Bytes gesamt A → B | zusätzliche Spitzenbytes A → B |
|---|---:|---:|---:|
| conflict=false path=assemble-empty | 151 → 0 | 18864 → 0 | 12816 → 0 |
| conflict=false path=assemble-live | 156 → 156 | 19800 → 19800 | 12816 → 12816 |
| conflict=false path=query-empty | 151 → 0 | 18864 → 0 | 12816 → 0 |
| conflict=false path=query-blank | 151 → 0 | 18864 → 0 | 12816 → 0 |
| conflict=true path=assemble-empty | 149 → 0 | 14765 → 0 | 8717 → 0 |
| conflict=true path=assemble-live | 149 → 149 | 14765 → 14765 | 8717 → 8717 |
| conflict=true path=query-empty | 149 → 0 | 14765 → 0 | 8717 → 0 |
| conflict=true path=query-blank | 149 → 0 | 14765 → 0 | 8717 → 0 |

## Zusätzliche Featureprüfungen

- features-CTXEMPTY1.log — context-assembly ohne provenance auf dem Zweigkopf, 14 bestanden.
