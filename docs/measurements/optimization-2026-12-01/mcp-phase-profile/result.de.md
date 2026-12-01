# OPT12 · 1. Dezember 2026

Der eingefrorene Auswerter meldet kein Go. 42 Prozesse mit übereinstimmenden Antworten, alle sechs Standardzellen innerhalb beider Bänder. Beginn 17:10:17, Ende 17:12:41 Uhr Berlin. Kein Neustart.

Das eingefrorene Skript rotierte control, control2, instr. Der Regeltext nennt control, instr, control2. Beide Kontrollprogramme sind bytegleich. In der ersten Vorprüfung wurden drei Agentensitzungen anhand ihres Argumenttexts fälschlich als Arbeitsprozesse erfasst. Der Messläufer war noch nicht gestartet. Beide Vorprüfungen liegen neben den Rohdaten.

| Korpus und Fall | Kontrolle p50 / p95 (µs) | Anteil Ende zu Ende | Anteil an sechs Serverphasen | Beide Bänder eingehalten |
|---|---:|---:|---:|---|
| base w1-l5-e512 | 742.09 / 821.99 | 7.84 % | 11.55 % | ja |
| base w1-l5-e4096 | 660.71 / 749.67 | 8.65 % | 11.66 % | ja |
| base w1-l20-e512 | 1198.24 / 1250.68 | 12.88 % | 17.09 % | ja |
| base w1-l20-e4096 | 1184.06 / 1234.50 | 12.85 % | 17.10 % | ja |
| base w3-l5-e512 | 1026.02 / 1147.89 | 5.87 % | 7.00 % | ja |
| base w3-l5-e4096 | 1022.76 / 1138.66 | 5.95 % | 7.06 % | ja |
| base w3-l20-e512 | 1630.15 / 1737.18 | 9.68 % | 11.95 % | ja |
| base w3-l20-e4096 | 1638.79 / 1772.10 | 9.70 % | 11.93 % | ja |
| base w32-l5-e512 | 22045.30 / 23588.47 | 0.41 % | 0.42 % | ja |
| base w32-l5-e4096 | 22071.35 / 23377.95 | 0.40 % | 0.41 % | ja |
| base w32-l20-e512 | 22715.00 / 23902.83 | 0.83 % | 0.85 % | ja |
| base w32-l20-e4096 | 22949.64 / 23764.54 | 0.84 % | 0.86 % | ja |
| long_documents w1-l5-e512 | 832.74 / 915.39 | 7.12 % | 9.91 % | ja |
| long_documents w1-l5-e4096 | 867.79 / 920.76 | 8.07 % | 10.47 % | ja |
| long_documents w1-l20-e512 | 1532.91 / 1581.77 | 9.02 % | 10.90 % | ja |
| long_documents w1-l20-e4096 | 1259.99 / 1289.15 | 9.90 % | 12.20 % | ja |
| long_documents w3-l5-e512 | 1019.68 / 1468.34 | 6.46 % | 7.72 % | ja |
| long_documents w3-l5-e4096 | 1097.91 / 1588.35 | 6.93 % | 8.28 % | ja |
| long_documents w3-l20-e512 | 1834.14 / 1897.49 | 7.71 % | 9.17 % | ja |
| long_documents w3-l20-e4096 | 1533.38 / 1610.65 | 8.46 % | 10.18 % | ja |
| long_documents w32-l5-e512 | 16294.58 / 16853.95 | 0.59 % | 0.61 % | ja |
| long_documents w32-l5-e4096 | 16542.76 / 17252.66 | 0.72 % | 0.74 % | ja |
| long_documents w32-l20-e512 | 17506.55 / 18168.30 | 0.98 % | 1.00 % | ja |
| long_documents w32-l20-e4096 | 17062.39 / 17727.70 | 0.83 % | 0.85 % | ja |

Es entscheiden ausschließlich die sechs l5-e512-Zellen. Synthetische Anfragen eines Clients im selben Prozess, dichter Anfrageabstand, Aufwecken zwischen Tokio-Threads in der Ende-zu-Ende-Zeit enthalten. Die vollständigen Phasen, Quotienten und Zeiten aller Arme stehen in summary.json. runs.jsonl verweist auf die einzelnen Rohdateien.
