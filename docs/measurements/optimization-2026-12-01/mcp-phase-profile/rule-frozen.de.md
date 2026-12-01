# OPT12 · MCP-Suche: Phasenprofil (Regel, Fassung 2)

**Frage:** Liegt die Zeit einer MCP-Suche in der Suche selbst oder im Zusammenbau der Antwort? Lohnt ein Kandidat ohne Vertragsänderung, also das zweite Parsen und die doppelte Budgetprüfung? Plan: `PLAN.md`.

## Stände und Programme

- **Quelle:** `4377b73592ec6c864b308a03d96e21564563b55c` per `git archive`, zweimal:
  - `src-control` unverändert;
  - `src-instr` = `src-control` + `apply_phases.py` (`instrumentation.diff`, nur `src/mcp.rs` und `src/lib.rs`).
- **Phasen in `src-instr`:**
  - Ausschnitt aus `execute`, Werkzeug `airust_search`: `retrieve` (Optionen und Suche), `sources` (Prüfung und Quellen je Treffer), `reparse` (`serde_json::from_str::<Value>(response.to_json())`), `assemble` (`json!`);
  - im `and_then`: `budget_check` (`CheckedData::new`, also `json_fits`);
  - in `checked_result`: `envelope_check` (Hülle, `CallToolResult::structured` und `json_fits`).
  - Abgelegt in einem prozessweiten `Mutex<Vec<…>>` (`airust::lab_phases`, nur im Labor), den der Antrieb nach jeder Antwort leert.
- **Antrieb** `bench/src/main.rs`, für alle Arme gleich:
  - `McpServer::from_entries` mit `McpLimits::default()`, nur `max_messages_per_second` = 1.000.000 und `max_inbound_bytes_per_second` = 1 GiB. Mit dem Standardwert 256/s trennt der Server einen schnellen Client mit „frame rate limit“.
  - Verbindung über `McpServer::serve` an einem `tokio::io::duplex` (4 MiB), `initialize`, dann je Anfrage ein `tools/call` `airust_search`.
  - **Ende-zu-Ende** = vom Schreiben der Anfrage bis zur vollständig gelesenen Antwortzeile, im selben Prozess, mit dem Transport von rmcp.
- **Arme:** `control`, `control2` (bytegleiche Kopie, Rauschband) und `instr`. Release mit thin LTO, eine Codegen-Unit, `--offline`, getrennte Target-Ordner.

## Korpora und Fälle

- **Korpora:** `base` (20.000 × 40 Wörter) und `long_documents` (5.000 × 160), Generator und Vokabular (2.000 Wörter) wie bei OPT-03 Stufe 1.
- **12 Fälle je Korpus, insgesamt 24 Zellen:** Anfragen mit 1, 3 und 32 Wörtern × `limit` 5 und 20 × `excerpt_bytes` 512 und 4.096. Je Fall 30 feste, verschiedene Anfragen.
- **Je Prozess:** zuerst 3 ungezählte Anfragen je Fall, dann alle Fälle mit je 30 gezählten Anfragen.

## Vor dem Einfrieren geprüft (ohne Zeitnahme, Modus `oracle`)

- `control` und `instr` liefern in allen 24 Fällen beider Korpora gleiche Antworten: Prüfsumme der Antwortzeilen ohne `id`, Bytes, Treffer und Fehler.
- Keine Fehlerantwort.
- Bei `limit` 20 begrenzen die Byte-Budgets die Treffer auf 6–17. Das ist das Verhalten des Produkts, kein Fehler des Aufbaus.
- `auswerten.py` an künstlichen Beständen: Go, kein Go, Aufschlag zu hoch (nicht entscheidbar), Prozess fehlt (nicht entscheidbar).

## Ablauf

- 7 Runden. Je Runde die Korpora in `rotate(Korpora, r)`, je Korpus die Arme direkt nacheinander in `rotate([control, instr, control2], r)`. Zusammen 42 Prozesse.
- Je Prozess: Last vor und nach dem Lauf, Exit-Code, Zeitlimit 900 s, Rohausgabe als eigene Datei, Abgleich aller Fälle mit dem Orakel (Prüfsumme, Bytes, Treffer, Fehler).
- Kein Wiederholen, keine Ausreißerentfernung. Start nur ohne `testctl`-Sperre und mit „frei zum Messen“ in dc2b2f25.
- Geschätzte Laufzeit unter 10 Minuten.

## Auswertung (`auswerten.py`)

- **Schätzer:** Rang `ceil((n−1)·f)`. Gepoolt sind je Zelle (Korpus × Fall) und Arm 7 × 30 = 210 Werte.
- **Vollständigkeit:** je Arm und Korpus genau 7 verwertbare Prozesse, je Prozess alle 12 Fälle mit 30 Werten, bei `instr` alle sechs Phasen mit 30 Werten. Sonst ist die Reihe nicht entscheidbar.
- **Bänder je Zelle** (nicht für die ganze Reihe):
  - Rauschband `control2`/`control`, Median Ende-zu-Ende in [1/1,10; 1,10];
  - Aufschlag `instr`/`control`, Median Ende-zu-Ende ≤ 1,10.
  - Eine Zelle, die ein Band verfehlt, zählt nicht für das Go.
- **Zeitstempel:** Die Zeitstempel kosten je Anfrage 7 Paare, also rund 0,3 µs bei rund 20 ns je Aufruf (Eichung aus MEMCOST1). Bei Ende-zu-Ende-Zeiten im Bereich von 0,1 bis mehreren ms wird nicht bereinigt.
- **Angreifbar ohne Vertragsänderung:** `reparse` + `budget_check` + `envelope_check`. Die Kandidatenzahl (`count.max(100)`) ändert die Rangfolge und ist deshalb eine Vertragsfrage, nicht Teil dieser Regel.
- **Go je Zelle:** Die Zelle hält beide Bänder, und der Median der angreifbaren Summe je Anfrage ist ≥ 0,15 × Median Ende-zu-Ende von `instr`.
- **Es entscheiden nur die sechs Standardzellen** `l5-e512` (1, 3 und 32 Wörter × beide Korpora). Der Standard ist `limit` 5 und `excerpt_bytes` 512. Alle übrigen Zellen werden berichtet.
- **Go für einen Kandidaten:** vollständig, alle Orakel gleich, und mindestens eine der sechs Standardzellen hat Go.
- **Kein Go:** vollständig, alle Orakel gleich, alle sechs Standardzellen halten die Bänder, und keine erreicht 15 %. Dann ist OPT12 mit diesem Phasenprofil als Beleg geschlossen.
- **Sonst nicht entscheidbar.**
- **Bericht:** je Zelle Median und p95 aller Arme, Quotienten, Mediane aller Phasen, angreifbarer Anteil an Ende-zu-Ende und an der Summe der sechs Phasen (Zeit im Server).

## Grenzen

- Synthetische Korpora, ein Client, im Prozess. Kein Netz, keine stdio-Leitung.
- Die Anfragen folgen dicht aufeinander; reale Abstände zwischen Anfragen bildet die Reihe nicht ab.
- Der Antrieb läuft auf der mehrfädigen Tokio-Laufzeit. Das Aufwecken zwischen Threads steckt im Ende-zu-Ende-Wert und verkleinert den Anteil.
- Die Serialisierung durch rmcp beim Senden steckt im Rest (Ende-zu-Ende minus Phasen) und wird nicht einzeln gemessen.
- Ergebnis gilt für diesen Host.
