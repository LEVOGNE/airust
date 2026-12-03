# ANNFALLBACK1 auf bfdc6d0

f8834b91d165a501039d177e866650f1e2c13fea Count eligible vectors during the exact ANN fallback

Bei 100 Vektoren spart der Rückfall 100 zusätzliche Besuche im lexikalischen Index. Mit Scope sinken die includes-Aufrufe von 200 auf 100 bei gleicher Zahl besuchter Vektoren. Die beiden Mindestwerte für den Score schließen einmal alle und einmal keine dieser Treffer ein. Der Rückgabezähler erfasst die vom Scope zugelassenen Vektoren in beiden Fällen.

Die Vergleiche erfassen Modus, Kandidatenzahl, IDs und Score-Bits. A-regression.log und B-regression.log enthalten zusätzlich die paarweise verglichenen ProgressEvents und Fehler beim Abbruch vor dem ersten Aufruf und auf jeder Meldung aller fünf exakten Modi. Im größeren Fall mit 513 Vektoren löst der Beobachter den Abbruch auch bei Position 512 aus.

## Vergleich auf Basis und Kandidat

Die neuen Verhaltenstests bestanden auch auf dem unveränderten Produktcode der Basis. Die Arbeitszählung unterscheidet die Implementierungen. zaehlung.tsv enthält die tatsächlichen Operationszahlen und SHA-256 der gleichen Ausgabesignaturen. A.diff und B.diff sind die vollständigen Patches für die beiden instrumentierten Laborkopien. laborquellen.tsv enthält die Quellprüfsummen. Sie lassen sich auf den genannten Ständen mit git apply reproduzieren.

- fallback_counts_scores_and_reports_match_exact_search

Jede Fehlervariante wurde separat übersetzt und scheiterte am erwarteten Test. Der Diff steht neben dem jeweiligen Protokoll.

- rot.log — fallback_counts_scores_and_reports_match_exact_search

## Ausführung

Für die Belege liefen cargo test --offline --locked --features hnsw,execution und die benannten Testfunktionen mit eigenem Labor-Target. Im unveränderten Basisarchiv liefen alle vier Vertragstests mit hnsw,execution,context-assembly,provenance. Fehlervarianten enthalten allein die in rot.diff bzw. rot2.diff gezeigte Änderung.

quick --candidate 20261203T033707Z-bf57637a mit separatem Zielordner und Kandidatenkopf. 8 Prüfbereiche ausgeführt, 0 übernommen, keine übersprungenen Bereiche und keine Lücken. Clippy für Standard und alle Features jeweils mit -D warnings bestanden. risiko.json enthält den zusätzlichen Abgleich der geänderten Pfade gegen die Testplan-Auslöser. Die neuen Integrationstests gehören zu keiner Gruppe von scripts/run_miri.py.

Alle Builds mit nice 19 und CARGO_BUILD_JOBS=4. Das Ergebnis beruht auf Zählungen und Gleichheitsprüfungen.

All-Features-Tests gemäß Runner: 1030 bestanden, 3 direkt als ignored ausgewiesen. Zwei Hilfstests laufen über ihre Elterntests. Der große Memory-Grenztest ist dem schweren Profil zugeordnet.

- test persistence::tests::crash_writer_child ... ignored, launched only by the parent crash-recovery test
- test reranking::process::tests::collected_elsewhere_inner ... ignored, runs only inside a_pool_replaces_an_idle_worker_that_was_collected_elsewhere
- test the_default_snapshot_limit_admits_100000_memory4_records_and_refuses_150000 ... ignored, heavy: about 30 s in a debug build; run with --ignored in a heavy group

## Zusätzliche Featureprüfungen

- features-ANNFALLBACK1.log — hnsw ohne execution auf dem Zweigkopf, 9 bestanden.

Die Protokolle unter vorlauf-gemeinsames-target/ dokumentieren den verworfenen Laborvorlauf mit gemeinsamem Cargo-Target. Für die Zählungen und Fehlervarianten oben wurde jeder Arm in einem eigenen, zuvor unbenutzten Target aus dem vorgesehenen Quellpfad neu übersetzt.
