# BOTERRMSG1 – Übergabe

**Kandidat `85113611fa2fcf827cdaa79588c7f1288310c31f` auf `ee6efe078cc448d43454ff4babb294bf8f49920e`.**

Der Wert von `error_msg` ändert sich sichtbar über HTTP und für neu gespeicherte Scheduler-Läufe. Der rohe Fehlertext neuer Scheduler-Läufe wird nirgends in den Laufdaten gespeichert. Das ist beabsichtigt und begrenzt die nachträgliche Fehlersuche. Alte DB-Zeilen bleiben über SQLite und den öffentlichen Rust-Leser roh lesbar. Die HTTP-Projektion redigiert auch Altzeilen.

Öffentliche Items und Signaturen, DB-Schema, Statuswerte und JSON-Form bleiben unverändert. `null`, Laufzähler und die festen Stop-/Task-Meldungen bleiben erhalten. Ein exakter kanonischer HTTP-Status oder die bereits redigierte Klammerform ergibt allein den festen Kontext mit numerischem Status. Der direkte DB-Schreibpfad und die öffentlichen Crawler-/Processor-Aufrufe bleiben unverändert.

Offen ist **BOTLOGURL1**. Die Links-Modus-Zeile in `src/web/bots/crawler.rs` schreibt weiterhin die rohe URL nach stderr. Sie wurde hier nicht bearbeitet.

## Prüfbelege

- Rotprobe Scheduler ohne Redaktion: der Speichertest scheitert.
- Rotprobe Route ohne Redaktion: der Altzeilen-Test scheitert.
- Rotprobe HTTP-Status mit freiem Suffix: der Test für exakten Status scheitert.
- Frischer Quick `20261218T141228Z-8958db09`, Exit 0, 1260 s, 15 Bereiche.
- Alle drei neuen Tests und beide BOTFINISH1-stderr-Tests sind im All-Features-Log grün.

| Fuzz-Bereich | INITED | DONE | Suche danach |
|---|---:|---:|---:|
| fuzz-lexical/short | 974 | 3105 | 2131 |
| fuzz-knowledge/short | 7 | 16952 | 16945 |
| fuzz-memory/short | 2 | 55689 | 55687 |
| fuzz-mcp/short | 5 | 3260 | 3255 |
| fuzz-model-worker/short | 2 | 1674222 | 1674220 |
| fuzz-pdf/short | 1519 | 3841 | 2322 |

Berichtslücken:
- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Diff, die drei Rot-Diffs und ihre Quellen-Prüfsummen, Quick-Bericht sowie Ausführungsprotokolle sind im Manifest erfasst.
