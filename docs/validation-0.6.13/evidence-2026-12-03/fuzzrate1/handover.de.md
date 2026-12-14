# FUZZRATE1 · Umsetzung und Übergabe

Von c67a283a an AIRust (982fbe51). Freigabe 03.12.2026 22:49: FUZZRATE1 für 0.6.13 nach Vorschlag `../VORSCHLAG-KNOWLEDGE.md`, ohne Zeitvergleich der Ausführungsraten.

- **Zweig:** `opt/FUZZRATE1`, Commit `687c2ee74c8dc5393597746cc4051dd6970d4032` auf `47cd007` (ein Commit). Eigener Arbeitsbaum `$TMPDIR/wt-fuzzrate1`; in `wt-0.6.13` nichts angefasst.
- **Geändert:** nur `tests/support/fuzz_knowledge.rs` (bedingter Speicherblock) und `tests/knowledge_snapshots.rs` (drei Eingaben in der deterministischen Liste). Kein Produktcode, kein `unsafe`, keine Abhängigkeit (`fuzzrate1.diff`, `commit.txt`).

## Änderung

- `publish = cfg!(not(miri)) && valid && data.get(1) & 0x3f == 0x22`.
- Der Block für `retained.json` läuft bei `publish || !valid`:
  - Ziel mit `retained original` anlegen;
  - `save` muss genau bei `valid` gelingen;
  - danach Zielbytes vergleichen:
    - gültig: gegen `serde_json::to_vec_pretty(snapshot.get_examples())`, neu;
    - ungültig: gegen `retained original` wie bisher.
  - Verglichen wird über `String::from_utf8(..).ok()`. Das ist bytegenau, und die Meldung bleibt lesbar.
- Die bisherigen `#[cfg(miri)]`/`#[cfg(not(miri))]`-Zweige und die zwei Kommentarzeilen entfallen. Unter Miri ist `publish` immer falsch, also läuft dort wie bisher nur der Ablehnungsweg.
- **Unverändert für jede Eingabe:**
  - Snapshot-Invarianten;
  - beliebige Datei am exakten Limit und ein Byte darunter;
  - Quellbytes;
  - bekannte Datei laden und Werte prüfen;
  - abschließender Vergleich von `known.json`, jetzt außerhalb des bedingten Blocks.
- **Neue Eingaben:**
  - `08 22`: leer, gültig, veröffentlicht;
  - `03 22`: drei Beispiele mit allen Ausgabearten, veröffentlicht;
  - `0b 19`: Gewicht −1, abgelehnt, Ziel bleibt; auch unter Miri.

## Auswahl, nachgerechnet (ohne Kampagnenlauf)

`auswahl-rechnung.py` → `auswahl-rechnung.txt`, aus der Seed-Folge in `tests/knowledge_snapshots.rs`.

- **128 native Eingaben:**
  - ungültig bei Länge 11, 30, 41, 73, 77, 108; alle sechs gehen weiter durch den echten Fehlerpfad;
  - veröffentlicht bei Länge 50 (2 Beispiele), 66 (5) und 116 (0).
- **Miri:** Die 8 Eingaben enthalten keinen ungültigen Snapshot. `0b 19` deckt dort die Ablehnung ab.
- **Feste Liste:** `{"examples":[]}` veröffentlicht ebenfalls (3 Beispiele). `08 22` und `03 22` veröffentlichen, `0b 19` wird abgelehnt.
- **Timeout-Eingabe `73 19 23`:** gültig, `0x19 & 0x3f = 0x19`, kein Speichervorgang.

## Nachweise

| Prüfung | Ergebnis | Belege |
|---|---|---|
| native `knowledge_snapshots`, `687c2ee`, eigenes Target | 3/3 | `test-kandidat.log` |
| Rotprobe: `save_bounded` meldet `Ok(())` ohne zu schreiben, Labortest nur mit `03 22`, Kopie `$TMPDIR/fr-rot`, eigenes Target | rot: `tests/support/fuzz_knowledge.rs:88`, `left: Some("retained original")`, `right:` das erwartete Pretty-JSON | `rot.diff`, `rot-mutation.py`, `rot-test.rs`, `rot.log` |
| Rücknahme: `src/`, `Cargo.toml`, `Cargo.lock` per `diff -r` inhaltsgleich zu `687c2ee`, gleicher Labortest | 1/1 | `ruecknahme.log` |
| Miri `training-properties` (`run_miri.py --groups training-properties`, nightly, Tree Borrows) | 3/3, Exit 0, 36,7 s | `miri-training-properties/` |
| quick Basis `20261203T220056Z-9d9c0b59` auf `47cd007`, nur als Baseline für die Risikoauslöser | 8/8 ausgeführt, grün (test-all 1.052) | `quick-basis-summary.log`, `quick-basis-run.json` |
| quick `--candidate` `20261203T221354Z-5dbb8b6f`, merge candidate `687c2ee` | grün: 6 ausgeführt, darunter test-all 1.052 bestanden, 3 ignoriert, und `fuzz-knowledge/short` (Auslöser `tests/support/fuzz_knowledge.rs`); 3 übernommen (contracts, controller, pdf-backend, gleiche Eingaben aus dem Basislauf) | `quick-kandidat-summary.log`, `quick-kandidat-run.json`, `quick-kandidat-logs/` |

**Warum zwei quick-Läufe:** Ein frischer Arbeitsbaum ohne quick-Baseline prüft die Risikoauslöser nur gegen `HEAD`. Bei einem sauberen Kandidaten ist das leer, und `fuzz-knowledge/short` liefe nicht. Der Basislauf setzt deshalb die Baseline auf `47cd007`.

**`fuzz-knowledge/short`, nur berichtet:**
- 7.940 ausgeführte Einheiten in 61,2 s Fuzz-Zeit, also etwa 130 Ausführungen je Sekunde; 94,4 s mit Bau;
- Seed `1651871169`, Spitzen-RSS 318 MB;
- frischer, leerer Korpus (0 → 216 Dateien), keine Artefakte, „no crash found within the search budget“.
- **Nicht vergleichbar** mit dem roten Lauf `20261203T204738Z-2b4ab453`: anderer Korpus, andere Plattenlast, kein gepaarter Lauf. Das ist keine Zeitaussage.
- **Nicht gezählt:** wie viele Eingaben im Lauf tatsächlich gespeichert haben.

Beide Protokolle der Rotprobe zeigen `Compiling airust v0.6.12 ($TMPDIR/fr-rot)` und die Quellhashes.

## Last

- Vor jedem Bau geprüft: kein `measure.py`, keine `.testctl/lock` im Hauptordner.
- Die Prüfkette des Release-Threads lief parallel in `wt-0.6.13`.
- Werte in `last.txt` und `miri-lauf.txt` sowie in den Kopfzeilen der Protokolle.

## Belege

`belege.sha256` über alle Dateien dieses Ordners außer sich selbst.
