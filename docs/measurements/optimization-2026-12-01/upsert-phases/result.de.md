# UPSERT1 Schritt 1 · 1. Dezember 2026

**Go für die Postings-Schleife (U2) in allen drei Modi.** 45 von 45 Prozessen gültig, alle Snapshots wie erwartet, alle Kontroll- und Instrumentierungsbänder eingehalten. Neue IDs und leeres Journal in allen drei Modi. Beginn 17:12:47, letzte Probe 17:13:49, Auswertung fertig 17:13:56 Uhr Berlin. Kein Neustart.

## Bestandswachstum

Differenz der bereinigten Phasenmediane über alle Operationen, viertes minus erstes Bestandsviertel, in Nanosekunden.

| Phase | versioned | memory0 | memory4 |
|---|---:|---:|---:|
| validate_normalize | +0 | -10 | +0 |
| revision_checks_id | +70 | +80 | +90 |
| tokenize_terms | +20 | +20 | +90 |
| index_setup | -10 | -10 | +20 |
| remove | +30 | +40 | +30 |
| postings | +380 | +390 | +391 |
| normalized_ids | +40 | +30 | +60 |
| documents | +40 | +40 | +40 |
| metadata | +0 | +0 | +10 |
| versions | +40 | +40 | +50 |
| journal | +0 | +0 | +0 |
| outer_rest | +0 | +100 | +4300 |

## Auswahl ab dem gepoolten p95 des instrumentierten Arms

| Modus | Bereinigter Median U2 | Median der äußeren Zeit im Ausschnitt | Anteil |
|---|---:|---:|---:|
| versioned | 3699.1 ns | 9240 ns | 40.03 % |
| memory0 | 3749.1 ns | 10870 ns | 34.49 % |
| memory4 | 2439.1 ns | 17870 ns | 13.65 % |

In versioned bestimmt upsert die äußere Zeit. Bei memory0 und memory4 beeinflussen auch die übrige Memory-Arbeit und bei memory4 Konflikte die Auswahl der p95-Operationen. Die Viertel umfassen alle Operationen. Die Messung weist Zeitanteile für diese Arbeitslast nach. Welche Änderung sie tatsächlich verkürzt und welche Folgen sie für kurze Suchen hätte, bleibt offen.

Alle Phasen, Eichwerte, Zähler und Bänder stehen in summary.json, die Prozessliste vor dem Start in preflight-20261201.txt, die 45 Rohdateien unter runs/ und ihr Index in runs.jsonl.
