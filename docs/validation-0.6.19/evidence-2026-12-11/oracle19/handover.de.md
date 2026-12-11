# ORACLE19

`opt/ORACLE19`, Commit `babb986008facbd77db6be7a36f0c1c2fc100dd9` auf `92d99a1`. Drei Integrationstests in `tests/mcp.rs`, `tests/evidence_count_import.rs` und `tests/feedback_count_import.rs`.

| Fall | Basis | Erwartung auf beiden Ständen |
|---|---|---|
| MCP: Mehrbyte-Text an der Eintragsgrenze | `a090323` | Sechs Bytes werden geladen. Sieben Bytes bei passender Dateigröße liefern `entry text bytes`. Bei beiden Dateien greift ein um ein Byte zu kleines Dateibudget zuerst mit `input file bytes`. |
| Evidence: `data.proofs = null` und falsche Prüfsumme | `cb65e7b` | JSON-Datenfehler `invalid type: null, expected a sequence` mit identischen Meldungsbytes einschließlich Position. |
| Feedback: `events` und `ev\u0065nts` im selben Objekt | `cb65e7b` | JSON-Datenfehler `` duplicate field `events` `` mit identischen Meldungsbytes einschließlich Position. |

Alle sechs gezielten Läufe waren grün, namentlich mit `--exact` und ohne Standardfeatures. Die Tests liegen in getrennten Basisarchiven, die nur die Testdateien des Kandidaten erhalten. Die Testdatei-Hashes stimmen zwischen dem jeweiligen Basisarchiv und dem Kandidaten überein. Alle geprüften Produktdatei-Hashes entsprechen ihren Ausgangscommits.

## Quick

`20261211T010848Z-d95abd0b` auf `babb986008facbd77db6be7a36f0c1c2fc100dd9`: acht Bereiche bestanden, davon 279 Standardtests und 1119 Tests mit allen Features, dort 3 ignoriert. Alle drei neuen Tests liefen namentlich. Der Laborplan setzt Miri und eigenständige Fuzz-Läufe während der Tiefenkette aus.
