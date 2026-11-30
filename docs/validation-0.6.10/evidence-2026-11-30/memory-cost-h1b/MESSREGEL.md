# MEMCOST1 · H1b-Kandidat: M5-Regel (eingefroren zur Bestätigung durch AIRust)

**Rahmen:** AIRust in 982fbe51, 30.11. um 15:27 und 15:37. Bei Abweichungen gilt der Wortlaut dort.

## Stände

- **A:** `4377b73592ec6c864b308a03d96e21564563b55c` (work-0.6.10, MEMLOAD1-B übernommen; von AIRust am 30.11. um 16:57 bestätigt).
- **A2:** bytegleiche Kopie des A-Programms.
- **B:** `opt/MEMCOST1-H1b` auf A, zwei Commits:
  1. `35f72b4` Aussagen im Index;
  2. `a694f5c` geteilte ID als `Arc<str>`.

  Gemessen wird der Zweigkopf `a694f5c`; die volle Commit-ID steht in `identities.txt`.
- **Quelle:** je Arm per `git archive`. Gebaut wird `bench/` (Labor-Kopie von `examples/memory_benchmark.rs`, Release mit thin LTO, eine Codegen-Unit, `--locked --offline`) in getrennten Target-Ordnern. Das Produkt bleibt unverändert.

## Zellen (Modi des Laborprogramms)

| Modus | Inhalt | gegenüber `examples/memory_benchmark.rs` |
|---|---|---|
| `versioned` | `VersionedIndex::upsert`, 100.000 Einträge | unverändert |
| `memory0` | `remember` ohne Aussagen | unverändert |
| `memory4` | `remember` mit vier Aussagen, 50.000 Subjekte, Politik `Report` | unverändert |
| `memory4s` | wie `memory4`, aber `ConflictPolicy::SupersedeOlder` | neu |
| `memory4u` | wie `memory4`, aber eindeutige Subjekte (`subject{4i+k}`), also keine früheren Datensätze je Paar | neu |

- Jeder Modus `memory*` misst nach dem Aufbau wie bisher 20 Frische- und 20 Retention-Durchläufe. Danach schreibt er die Prüfsummen von Snapshot und Ablöseliste (`superseded_by` aller 100.000 IDs) in `extra`.
- **Orakel**, ohne Zeitausgabe, mit `<modus> oracle` (nach AIRust, 30.11. 18:15). Das Programm gibt nur Prüfsummen aus:
  - Snapshot und Ablöseliste nach dem Aufbau;
  - eine Prüfsumme über Revision, `conflicts` und `superseded` aller 100.000 Ergebnisse von `remember`;
  - der Frischebericht;
  - die 20 Retention-Berichte;
  - Snapshot und Ablöseliste nach der Retention.
  - A und B müssen in allen vier memory-Modi in allen Prüfsummen gleich sein, geprüft vor dem Einfrieren (`oracle/`).
  - Die gemessenen Läufe vergleichen ihre Prüfsummen nach der Retention mit dem Orakel von A.

## Ablauf

- 5 Runden. Je Runde laufen die fünf Modi in der Folge `rotate(Modi, r)`, und je Modus die drei Arme direkt nacheinander in `rotate([A, A2, B], r)` (nach AIRust, 18:15). B läuft so nie systematisch zehn Prozesse nach A.
- Je Zelle ein frischer Prozess, seriell, zusammen 75 Prozesse.
- Je Prozess: Last vor und nach dem Lauf, Exit-Code, Zeitlimit 900 s, Rohausgabe als eigene Datei, Abgleich der Prüfsummen von Snapshot und Ablöseliste nach der Retention mit dem Orakel von A.
- Kein Wiederholen, keine Ausreißerentfernung. Start nur ohne `testctl`-Sperre und nur mit „frei zum Messen“ aus dc2b2f25.

## Auswertung

**Schätzer:**
- Gepooltes p50 und p95: alle Operationen eines Arms und Modus über die 5 Runden, Rang `ceil(n·p) − 1` wie im 0.6.6-Skript. Bei Frische und Retention gilt dasselbe für die Durchlaufzeiten.
- Prozess-p95: je Prozess derselbe Rang über seine 100.000 Operationen.
- RSS-Zuwachs: Median über die 5 Prozesse von `rss_after_build − rss_baseline`.

**Kontrolle:** A2/A in [1/1,10; 1,10] für gepooltes p50 und p95 von `remember` bzw. `upsert` in allen fünf Modi und für p50 und p95 von Frische- und Retention-Durchlauf in `memory4` und `memory4s`. Sonst ist die Reihe nicht entscheidbar. A2/A beim RSS-Zuwachs wird berichtet.

**Vollständigkeit:** je Arm und Modus genau 5 Prozesse mit den Runden 0–4, je 100.000 Operationen, alle Orakel gleich. Sonst ist die Reihe nicht entscheidbar.

**Kosten**, B/A ≤ 1,10:
- gepooltes p50 und p95 von `remember` in `memory0`, `memory4s` und `memory4u`;
- gepooltes p50 von `remember` in `memory4`;
- p50 und p95 von `upsert` in `versioned`;
- p50 und p95 von Frische- und Retention-Durchlauf in `memory4` und `memory4s`.

**Speicher:** RSS-Zuwachs B/A ≤ 1,05 in `memory0`, `memory4`, `memory4s` und `memory4u`.

**Produktkriterien mit B** (M5.4 und M5.5 hier je Modus `memory0` und `memory4`, strenger als das gepoolte 0.6.6-Skript):
- M5.1: p95 `memory0` / `versioned` ≤ 1,25;
- M5.3: RSS `memory0` / `versioned` ≤ 1,5;
- M5.4: Frische p95 ≤ 1.000 ms;
- M5.5: Retention p95 ≤ 1.000 ms.

**Gewinn in zwei Stufen:**
- **Aufnahme** (Fassung von AIRust, 30.11. 16:58, vor jedem Kandidatenwert festgelegt): entscheidbar, alle Kosten und Produktkriterien erfüllt, und in `memory4` beides:
  - gepooltes p95 B/A ≤ 0,95 über alle 500.000 Operationen je Arm;
  - in jeder der fünf Runden ist das Prozess-p95 von B kleiner als das von A derselben Runde, also B < A, nicht ≤ 0,95.
  - Grund: Das Prozess-p95 desselben Programms schwankt zwischen Runden um etwa ±2,5 % (`control` in Schritt 1: 19.521–20.530 ns). Der gepoolte Wert misst den Gewinn, die Bedingung je Runde stellt sicher, dass er nicht aus einzelnen Prozessen stammt.
- **M5.2 erfüllt:** zusätzlich gepooltes p95 `memory4` von B ≤ 18.000 ns. Dann schließt AIRust MEMCOST1.
- **Nur Aufnahme erreicht:** Der Code geht in 0.6.10, MEMCOST1 bleibt offen, und AIRust entscheidet den nächsten Schritt.
- **Aufnahme verfehlt:** Der Kandidat ist ein Negativergebnis. Keine Wiederholung mit neuer Regel.

**Bericht:** alle Quotienten, die Prozess-p95 je Runde, RSS, `minflt` (falls erfasst), Orakel und Last. Gemessen wird nur auf diesem Host, ohne Aussage zum Mac.

## Vor dem Einfrieren geprüft (ohne Zeitnahme, 30.11.)

- **Quellen:** `src-a` = `git archive 4377b73592ec6c864b308a03d96e21564563b55c`, `src-b` = `git archive a694f5c4bd6396d25a51017462a4cd584cf88dba`. Sie unterscheiden sich nur in `src/memory.rs` und `tests/memory.rs`.
- **`bench/src/main.rs`:** abgeleitet aus `examples/memory_benchmark.rs`, das in `4377b73` gleich `9a2e2f9` ist (`memory_benchmark-9a2e2f9.rs`).
- **Lockdatei:**
  - `bench-a/Cargo.lock` entstand per `--offline` aus der Repo-Lockdatei (`repo-Cargo.lock`). Alle 33 gebrauchten Pakete haben dieselbe Version wie im Repo, neu ist nur `memcost1-h1b-bench`.
  - Arm B baut mit derselben Datei `--locked --offline`.
  - Beide Bauprotokolle (`build-*.log`) zeigen die Übersetzung von `airust` aus der eigenen Quelle.
- **Programme:** `bin/a` = `bin/a2` = `bf11bd34…`, `bin/b` = `a65f7a3a…`.
- **Orakel** (`oracle/{a,b}-{memory0,memory4,memory4s,memory4u}.json`, ohne Zeitausgabe): A und B sind in allen sieben Prüfsummen und allen vier Modi gleich.
- **`measure.py` mit Attrappen:** 75 Prozesse, Verschränkung je Modus `rotate([A, A2, B], r)`, Orakelabgleich in allen Prozessen.
- **`auswerten.py` an fünf künstlichen Beständen** (Kopie mit 1.000 Operationen):
  - Aufnahme;
  - eine Runde mit B nicht schneller → keine Aufnahme;
  - kein Gewinn → keine Aufnahme;
  - A2/A bei den Durchläufen außerhalb des Bands → nicht entscheidbar;
  - ein Prozess fehlt → nicht entscheidbar;
  - M5.2 hängt an 18 µs.
- **Code B:** `quick --candidate` Lauf `20261130T171604Z-00bea835` bestanden. Sechs Fehlervarianten werden erkannt, der Referenzlauf auf A ist grün (`../h1b-belege/`).

**Start:** nur nach Bestätigung dieser eingefrorenen Fassung durch AIRust in 982fbe51, nach der Fertigmeldung von Rusterpret und mit „frei zum Messen“ in dc2b2f25. Befehl:
`cd /srv/az5-runner/projekte/airust-opt/local-lab/opt-MEMCOST1/h1b-messung && sha256sum -c frozen.sha256 && uv run --offline --no-project python -I measure.py && uv run --offline --no-project python -I auswerten.py`

**Laufzeit:** geschätzt 15–25 Minuten für 75 Prozesse. Schritt 1 brauchte rund 1,4 s je memory4-Schleife, dazu kommen Aufbau, Frische, Retention und Prüfsummen.
