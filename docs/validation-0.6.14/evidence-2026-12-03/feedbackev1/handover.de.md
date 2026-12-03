# FEEDBACKEV1 – Besuche beim Abruf der Feedback-Belege

A und A2 basieren auf `fed33e8`, B und der Kandidaten-Quick auf `6e2b063`. Die übernommenen Rohprotokolle stammen aus der ursprünglichen Prüfung. Diese Zusammenstellung für den 0.6.14-Bericht wurde am 04.12. ohne neuen Lauf gegen die Dateien geprüft.

| Anfrage bei 128 Ereignissen | ID-Limit | Besuche A | A2 | B |
|---|---:|---:|---:|---:|
| Fehlender Schlüssel | 128 | 128 | 128 | 0 |
| Zwei passende Ereignisse am Anfang | 128 | 128 | 128 | 2 |
| Letzter Treffer am Ende | 128 | 128 | 128 | 128 |
| Frühe Treffer, keine IDs angefordert | 0 | 0 | 0 | 0 |
| Frühe Treffer, eine ID angefordert | 1 | 1 | 1 | 1 |

A und A2 liefern identische Rohprotokolle. Alle RESULT-Zeilen von A und B sind bytegleich, einschließlich Ereignisreihenfolge, Kürzungsflag und Fehler für einen ungültigen Namensraum.

Die Rotprobe zählt für die Grenze nur hilfreiche Stimmen. Die sieben bisherigen Tests bestehen. Der zusätzliche Test scheitert am Kürzungsflag bei einer hilfreichen und einer nicht hilfreichen Stimme. Auf der Basis besteht dieser Test, auf dem Kandidaten bestehen alle acht Feedback-Tests mit execution.

Quick `20261203T201709Z-bb57d3bf` auf `6e2b063`: acht von acht Bereichen ausgeführt und bestanden. 275 Standardtests, 1.050 Tests mit allen Features, darunter separat drei als ignoriert markiert, sowie 16 Backend-Regressionen. Die Zählung misst Besuche, keine Laufzeit.
