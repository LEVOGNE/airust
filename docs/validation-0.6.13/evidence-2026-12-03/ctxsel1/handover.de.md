# CTXSEL1 auf bfdc6d0

f3fac7f05f84d241999f0598c2a71a0b9b365101 Keep context deduplication and graph state only on the paths that use it
1d59e6590a67c62368b720675dfe259d90458b25 Resolve provenance only for accepted context references

Die erste Änderung unterlässt das Nachschlagen und Eintragen des normalisierten Texts bei abgeschalteter Deduplizierung. Start-IDs sammelt sie nur bei eingehängtem Graph. Die zweite Änderung löst die Quellen erst für einen übernommenen Ausschnitt oder einen zusätzlichen Verweis auf.

Die TSV enthält Quellenlisten-Aufrufe, einzeln aufgelöste Referenzen, Normalisierungszugriffe, Einfügeversuche und Startlisten-Wachstum. Beim Referenzvergleich zählen sämtliche Bundle-Felder, Reihenfolge, Text und Bytegrenzen. Das Gegenbeispiel nutzt drei und vier Budgetbytes, einen drei Byte langen Folgebuchstaben sowie ein Inhaltsduplikat mit eigener Provenienz. Bei vollem Budget behält es seinen Verweis. Die Graphkontrolle steht in tests/context_engine.rs.

## Vergleich auf Basis und Kandidat

Die neuen Verhaltenstests bestanden auch auf dem unveränderten Produktcode der Basis. Die Arbeitszählung unterscheidet die Implementierungen. zaehlung.tsv enthält die tatsächlichen Operationszahlen und SHA-256 der gleichen Ausgabesignaturen. A.diff und B.diff sind die vollständigen Patches für die beiden instrumentierten Laborkopien. laborquellen.tsv enthält die Quellprüfsummen. Sie lassen sich auf den genannten Ständen mit git apply reproduzieren.

- selection_keeps_seen_without_dedup_and_uses_graph_seeds_only_for_expansion
- selection_preserves_duplicate_sources_after_budget_and_skips_partial_utf8

Jede Fehlervariante wurde separat übersetzt und scheiterte am erwarteten Test. Der Diff steht neben dem jeweiligen Protokoll.

- rot.log — selection_keeps_seen_without_dedup_and_uses_graph_seeds_only_for_expansion
- rot2.log — selection_preserves_duplicate_sources_after_budget_and_skips_partial_utf8

## Ausführung

Für die Belege liefen cargo test --offline --locked --features context-assembly,provenance und die benannten Testfunktionen mit eigenem Labor-Target. Im unveränderten Basisarchiv liefen alle vier Vertragstests mit hnsw,execution,context-assembly,provenance. Fehlervarianten enthalten allein die in rot.diff bzw. rot2.diff gezeigte Änderung.

Die DHAT-Zählungen unter heap/ verwenden uninstrumentierten Produktcode. Zwei unabhängige Prozessstarts je Arm ergaben identische Zahlen. Gezählt wird ausschließlich der assemble- oder query-Aufruf auf dem vorbereiteten Bestand. blocks zählt Allokationen, total die angeforderten und peak die maximal gleichzeitig zusätzlich belegten Bytes.

quick --candidate 20261203T034643Z-5eeb4adc mit separatem Zielordner und Kandidatenkopf. 8 Prüfbereiche ausgeführt, 0 übernommen, keine übersprungenen Bereiche und keine Lücken. Clippy für Standard und alle Features jeweils mit -D warnings bestanden. risiko.json enthält den zusätzlichen Abgleich der geänderten Pfade gegen die Testplan-Auslöser. Die neuen Integrationstests gehören zu keiner Gruppe von scripts/run_miri.py.

Alle Builds mit nice 19 und CARGO_BUILD_JOBS=4. Das Ergebnis beruht auf Zählungen und Gleichheitsprüfungen.

All-Features-Tests gemäß Runner: 1031 bestanden, 3 direkt als ignored ausgewiesen. Zwei Hilfstests laufen über ihre Elterntests. Der große Memory-Grenztest ist dem schweren Profil zugeordnet.

- test persistence::tests::crash_writer_child ... ignored, launched only by the parent crash-recovery test
- test reranking::process::tests::collected_elsewhere_inner ... ignored, runs only inside a_pool_replaces_an_idle_worker_that_was_collected_elsewhere
- test the_default_snapshot_limit_admits_100000_memory4_records_and_refuses_150000 ... ignored, heavy: about 30 s in a debug build; run with --ignored in a heavy group

## Angeforderter Speicher je Aufruf

| Fall | Allokationen A → B | Bytes gesamt A → B | zusätzliche Spitzenbytes A → B |
|---|---:|---:|---:|
| graph=false dedup=false budget=10 | 261 → 4 | 17320 → 656 | 1064 → 656 |
| graph=false dedup=false budget=8192 | 604 → 558 | 113448 → 93824 | 93288 → 77696 |
| graph=false dedup=true budget=10 | 261 → 5 | 17320 → 936 | 1064 → 936 |
| graph=false dedup=true budget=8192 | 604 → 597 | 113448 → 105320 | 93288 → 89192 |
| graph=true dedup=false budget=10 | 261 → 5 | 17320 → 720 | 1064 → 720 |
| graph=true dedup=false budget=8192 | 604 → 565 | 113448 → 101952 | 93288 → 81792 |
| graph=true dedup=true budget=10 | 261 → 6 | 17320 → 1000 | 1064 → 1000 |
| graph=true dedup=true budget=8192 | 604 → 604 | 113448 → 113448 | 93288 → 93288 |

## Zusätzliche Featureprüfungen

- features-CTXSEL1-first.log — context-assembly ohne provenance auf f3fac7f (erster Einzelcommit), 14 bestanden.
- features-CTXSEL1.log — context-assembly ohne provenance auf dem Zweigkopf, 14 bestanden.
