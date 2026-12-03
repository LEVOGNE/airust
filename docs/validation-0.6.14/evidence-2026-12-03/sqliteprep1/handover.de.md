# SQLITEPREP1 · Schreibbefehle je Stapel einmal vorbereiten (CORESCAN2 Rang 7)

- **Zweig:** `opt/SQLITEPREP1`, Commit `3c135ccb54847e599d22658b294cc18bfd5b7e9e` auf `fed33e8`. Arbeitsbaum `$TMPDIR/wt-sqliteprep1` von <thread>.
- **Auftrag:** AIRust, 982fbe51, 03.12. 21:38.

## Lesende Vorarbeit

- **Heute:** `SqliteStore::apply` (`src/storage/sqlite.rs:326–335` auf `fed33e8`) ruft je Änderung `tx.execute(sql, …)` auf. In rusqlite 0.43.0 ist das `self.prepare(sql)` plus `execute` (`rusqlite/src/lib.rs:633`), also je Element eine neue Vorbereitung ohne Zwischenspeicher.
- **`prepare_cached` passt nicht:** Sein LRU-Speicher je Verbindung (`STATEMENT_CACHE_DEFAULT_CAPACITY` = 16, `lib.rs:173`) behielte die Befehle über das Ende der Transaktion hinaus im Verbindungszustand. Verlangt war Wiederverwendung bis zum Ende der Transaktion.

## Änderung (1 Datei Code, 1 Testdatei; Diff `sqliteprep1.diff`)

- In `apply` gibt es zwei lokale `Option<Statement>` (Einfügen/Ersetzen, Löschen). Jeder Befehl wird beim ersten Gebrauch im Stapel vorbereitet, danach wiederverwendet, und vor `tx.commit()` mit dem Block finalisiert.
- **Fehlerreihenfolge unverändert:**
  - Eine Vorbereitung scheitert wie bisher bei der ersten Änderung ihrer Art.
  - Ein Ausführungsfehler bricht die Transaktion ab; Zeilen und Revision werden zurückgerollt.
  - Prüfungen vor der Transaktion (`prepare`, Revision, `next()`) unverändert.
- Kein `unsafe`, keine neue Abhängigkeit, öffentliche API unverändert.

## Test

`tests/storage.rs`, `sqlite_tests::statements_reused_within_a_batch_match_the_memory_store_and_roll_back_failures`:
- **Fünf Stapel gegen `MemoryStore` als unabhängiges Modell,** dateibasierter `SqliteStore`. Verglichen werden Generation, `upserts`, `deleted` und der vollständige Inhalt.
  - 300 Einfügungen;
  - gemischt: fehlendes Löschen, Löschen, neue Einfügung, Unicode-ID;
  - gemischt: Löschen, Ersetzen, fehlendes Löschen, Ersetzen;
  - nur fehlende Löschungen;
  - 40 abwechselnde Lösch- und Ersetzungsvorgänge.
- **Triggerfehler:**
  - zweites Einfügen scheitert;
  - zweites Löschen scheitert nach einem Löschen;
  - Einfügen scheitert nach Einfügen und Löschen.
  - Jeweils: der Fehlertext des Triggers kommt an, Revision und Inhalt bleiben unverändert.
- **Danach** ein erfolgreicher gemischter Stapel, wieder gleich dem Modell.
- Der Test besteht auch auf der Basis `fed33e8` (Quellhash `sqlite.rs` `e63c97f9…`, `basis-test.log`).

## Rotprobe

- **Variante:** Der Löschzweig greift auf den Platz des Einfügebefehls zu. Kopie per git archive, eigenes Target `$TMPDIR/target-sp-rot`.
- **Quelle:** `rotprobe-sqlite.rs`, sha256 `513c66b320f7cc1fde1caa07a78bbc8df2e3cb7924a028d4e7b4bb7e82a9c45c` (Kandidat `11b2e84b…`).
- **Log `rotprobe.log`:** „Compiling airust v0.6.12 (…/sp-rot)“. Rot sind der neue Test (`tests/storage.rs:541`, `left == right`) und `adapters_share_atomic_crud_revision_and_identity_contracts`.

## Zählung ohne Uhr

Labor in `zaehlung/`: rusqlite 0.43.0 als `[patch]` mit genau einer Zählstelle in `InnerConnection::prepare`, für beide Arme gleich. Die Bauprotokolle zeigen je Arm den eigenen Quellpfad.

| Fall | Ops | A `fed33e8` | B `3c135cc` |
|---|---:|---:|---:|
| put-1 | 1 | 5 | 5 |
| put-16 | 16 | 20 | 5 |
| put-256 | 256 | 260 | 5 |
| put-4096 | 4.096 | 4.100 | 5 |
| mixed-16 / -256 | 16 / 256 | 20 / 260 | 6 / 6 |
| delete-missing-16 / -256 | 16 / 256 | 20 / 260 | 5 / 5 |

Zähler, Generation und Inhalt (FNV) sind in allen Fällen gleich (`ergebnis-a.json` `d1ede6ca…`, `ergebnis-b.json` `36217b51…`).

## quick --candidate

- **Lauf:** `20261203T204709Z-a6b9ac1d` auf `3c135ccb`, eigener testctl-Zustand, bestanden.
  - fmt, clippy-default, clippy-all;
  - test-default: 275;
  - test-all: 1.050 bestanden, 3 ignoriert im Bestand;
  - contracts, controller, pdf-backend: 16.
- Das `test-all`-Log zeigt den Quellpfad `…/wt-sqliteprep1` und den neuen Test mit `ok`. Laufdatei und Logs liegen in `quick-run.json` und `quick-logs/`.
- **Last** (parallel die Prüfkette des Release-Threads): siehe `last.txt`, 18,04 beim Lauf, 9,32 danach.
- **Miri:** nicht ausgeführt, `tests/storage.rs` liegt in keiner Miri-Gruppe.

## Regelentwurf

`REGELENTWURF.md`, nicht eingefroren und ohne Messung. AIRust entscheidet nach der Zählung, ob sich eine Zeitmessung lohnt.
