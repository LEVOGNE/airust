# IDEALDCG1

Zweig opt/IDEALDCG1, Commit cffc084311de2ce71d5e1a6efa0ac13f644e4c82, Basis 4ad4bb7. Umsetzung und Laborprogramme vom Analyse-Agenten; Zählung, Rotprobe und Auswertung vom Chef-Entwickler am 2026-12-05 ausgeführt, weil der Analyse-Agent ohne Guthaben stand. Die Laborskripte sind unverändert übernommen.

`evaluate_ranking` sammelte für den idealen DCG alle positiven Urteile in einem Vektor und sortierte ihn. Grade sind durch `Judgments::new` auf 0 bis 31 begrenzt (einziger Konstruktor, keine Deserialisierung), daher reichen 32 Zähler; die Grade werden absteigend in derselben Folge ausgegeben wie zuvor sortiert, die Gleitkommasumme läuft in derselben Reihenfolge. `std::iter::repeat_n` ist seit Rust 1.82 stabil, die MSRV ist 1.89.

DHAT je Fall, Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus getrennten Archiven der Basis mit eigenem Zielordner, B aus dem Kandidaten. A und A2 zählen gleich, die Ausgaben (Metriken als JSON und nDCG-Bits) aller 72 Fälle sind in A, A2 und B bytegleich. Kein Fall wird in angeforderten Bytes oder Spitze schlechter.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| 0-mixed-0-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-mixed-0-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-mixed-1-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-mixed-1-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-mixed-10-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-mixed-10-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-ties-0-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-ties-0-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-ties-1-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-ties-1-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-ties-10-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-ties-10-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-zero-0-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-zero-0-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-zero-1-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-zero-1-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-zero-10-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 0-zero-10-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 1-mixed-1-relaxed | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-mixed-1-strict | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-mixed-10-relaxed | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-mixed-10-strict | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-ties-1-relaxed | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-ties-1-strict | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-ties-10-relaxed | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-ties-10-strict | 2 / 200 / 200 | 2 / 200 / 200 | 1 / 192 / 192 |
| 1-zero-1-relaxed | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1-zero-1-strict | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1-zero-10-relaxed | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1-zero-10-strict | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1024-mixed-1-relaxed | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-mixed-1-strict | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-mixed-10-relaxed | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-mixed-10-strict | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-mixed-1024-relaxed | 162 / 33720 / 32704 | 162 / 33720 / 32704 | 154 / 31680 / 31680 |
| 1024-mixed-1024-strict | 162 / 33720 / 32704 | 162 / 33720 / 32704 | 154 / 31680 / 31680 |
| 1024-ties-1-relaxed | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-ties-1-strict | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-ties-10-relaxed | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-ties-10-strict | 9 / 2232 / 1216 | 9 / 2232 / 1216 | 1 / 192 / 192 |
| 1024-ties-1024-relaxed | 162 / 33720 / 32704 | 162 / 33720 / 32704 | 154 / 31680 / 31680 |
| 1024-ties-1024-strict | 162 / 33720 / 32704 | 162 / 33720 / 32704 | 154 / 31680 / 31680 |
| 1024-zero-1-relaxed | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1024-zero-1-strict | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1024-zero-10-relaxed | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1024-zero-10-strict | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 1024-zero-1024-relaxed | 154 / 31680 / 31680 | 154 / 31680 / 31680 | 154 / 31680 / 31680 |
| 1024-zero-1024-strict | 154 / 31680 / 31680 | 154 / 31680 / 31680 | 154 / 31680 / 31680 |
| 64-mixed-1-relaxed | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-mixed-1-strict | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-mixed-10-relaxed | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-mixed-10-strict | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-mixed-64-relaxed | 13 / 1944 / 1888 | 13 / 1944 / 1888 | 9 / 1824 / 1824 |
| 64-mixed-64-strict | 13 / 1944 / 1888 | 13 / 1944 / 1888 | 9 / 1824 / 1824 |
| 64-ties-1-relaxed | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-ties-1-strict | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-ties-10-relaxed | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-ties-10-strict | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-ties-64-relaxed | 13 / 1944 / 1888 | 13 / 1944 / 1888 | 9 / 1824 / 1824 |
| 64-ties-64-strict | 13 / 1944 / 1888 | 13 / 1944 / 1888 | 9 / 1824 / 1824 |
| 64-zero-1-relaxed | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 64-zero-1-strict | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 64-zero-10-relaxed | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 64-zero-10-strict | 1 / 192 / 192 | 1 / 192 / 192 | 1 / 192 / 192 |
| 64-zero-64-relaxed | 9 / 1824 / 1824 | 9 / 1824 / 1824 | 9 / 1824 / 1824 |
| 64-zero-64-strict | 9 / 1824 / 1824 | 9 / 1824 / 1824 | 9 / 1824 / 1824 |
| 64-missing-10-strict | 2 / 199 / 199 | 2 / 199 / 199 | 2 / 199 / 199 |
| 64-missing-10-relaxed | 5 / 312 / 256 | 5 / 312 / 256 | 1 / 192 / 192 |
| 64-duplicate-10-strict | 2 / 196 / 196 | 2 / 196 / 196 | 2 / 196 / 196 |
| 64-duplicate-10-relaxed | 2 / 196 / 196 | 2 / 196 / 196 | 2 / 196 / 196 |
| 64-blank-10-strict | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 64-blank-10-relaxed | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

Basis-Orakel: der neue Test `ideal_grades_match_the_sorted_reference_bit_for_bit` besteht auf der Basis. Rotprobe (`1u8..=30` statt `1u8..=31`): der Test scheitert mit Assertion, nach Rücknahme kein Quelldiff und Einzeltest grün. Keine Zeitmessung.
