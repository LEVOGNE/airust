# RETAINSEQ1

Basis `cb65e7bb6a6371620be52a19e5b3541a36ce72b1`. Kandidat `aec628bda43f737a2e38f4291a14d1ff335b2493` auf `opt/RETAINSEQ1`.

`RetainSequence<T>` in `src/input.rs` hat drei Nutzer. Der Besucher wird nur mit mindestens einem der Features `mcp`, `evidence-freshness` oder `feedback` gebaut. Er behält bis zu Grenze plus eins und dekodiert weitere Elemente typisiert. Die Fachprüfungen folgen wie bisher erst auf den kompletten JSON-Import. Die ursprünglichen Kandidaten `6aa2d28` und `b2ccbc6` bleiben als Vergleich erhalten.

## Orakel und Rotprobe

Die acht Orakeltests wurden auf dem gepinnten Basisarchiv und nach Rücknahme der Rotprobe auf einem separaten Kandidatenarchiv mit denselben Features ausgeführt. Die MCP-Orakel aus `4640bca` sowie die bisherigen Evidence- und Feedback-Orakel blieben unverändert. Feedback ergänzt einen separaten Test für umsortierte Felder und die Array-Längen zwei, drei und vier. Die Tests vergleichen auch Fehlerbytes für fehlende, unbekannte und doppelte Felder sowie Reexport und Profilfingerabdruck gültiger Eingaben.

Eine einzige Mutation stoppt den gemeinsamen Besucher am ersten überzähligen Element. Je ein Orakel für MCP, Evidence und Feedback muss dabei am späten Syntaxfehler scheitern. Die Logs halten die verletzte Meldung und Exit 101 je Import fest. Die Rücknahme wird per Dateivergleich und erneuter Ausführung aller acht Orakel belegt.

## A/A2/B

Aus jedem Arm stammt ein separat gebautes Archiv. Für MCP wurden Eingaben, Bytebudget und Zählfenster von MCPCOUNT1 beibehalten, für Evidence und Feedback die ihrer Einzelzweige. `counts/heap.tsv` enthält alle Armwerte. Angeforderte Bytes zählen auch den Speicher vorübergehend dekodierter und wieder verworfener Elemente.

| Import | Einträge | Allokationen A/A2 → B | Angeforderte Byte A/A2 → B | Spitzenheap Byte A/A2 → B |
|---|---:|---:|---:|---:|
| mcp | 5.000 | 44.215 → 44.215 | 7.333.207 → 7.333.207 | 4.049.620 → 4.049.620 |
| mcp | 10.000 | 81.716 → 81.716 | 13.733.199 → 13.733.199 | 8.098.532 → 8.098.532 |
| mcp | 10.001 | 20.029 → 20.029 | 5.602.277 → 5.602.277 | 2.701.448 → 2.701.448 |
| mcp | 100.000 | 200.027 → 200.027 | 8.842.241 → 8.842.241 | 4.190.737 → 4.190.737 |
| evidence | 5.000 | 65.848 → 65.848 | 7.221.712 → 7.221.712 | 4.810.200 → 4.810.200 |
| evidence | 10.000 | 131.682 → 131.682 | 14.443.704 → 14.443.704 | 9.620.224 → 9.620.224 |
| evidence | 10.001 | 100.025 → 100.025 | 11.128.300 → 11.128.300 | 9.424.780 → 9.424.780 |
| evidence | 100.000 | 1.000.018 → 1.000.015 | 104.462.632 → 80.607.528 | 90.831.560 → 9.425.552 |
| feedback | 5.000 | 40.846 → 40.846 | 4.312.120 → 4.312.120 | 2.815.814 → 2.815.814 |
| feedback | 10.000 | 81.680 → 81.680 | 8.623.672 → 8.623.672 | 5.630.398 → 5.630.398 |
| feedback | 10.001 | 40.017 → 40.017 | 4.817.597 → 4.817.597 | 3.114.077 → 3.114.077 |
| feedback | 100.000 | 400.016 → 400.013 | 41.362.560 → 17.507.456 | 27.731.488 → 3.114.218 |

Für MCP stimmen alle drei Arme mit dem bisherigen B überein. Für Evidence und Feedback stimmen die B-Zeilen bytegleich mit den jeweiligen Einzelzweigen überein. A und A2 stimmen in allen zwölf Fällen überein.

## Quick

Lauf `20261211T004435Z-ddc921ae` auf `aec628bda43f737a2e38f4291a14d1ff335b2493`, alle acht Bereiche grün. Standard-Clippy und Clippy mit allen Features sind grün. 279 Tests im Standardlauf und 1116 mit allen Features bestanden, dort 3 ignoriert. Miri und eigenständige Fuzz-Läufe sind im Laborplan gemäß der laufenden Tiefenkette ausgesetzt.
