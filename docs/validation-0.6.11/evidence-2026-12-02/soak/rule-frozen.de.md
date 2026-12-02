# SOAK1 · Langzeitbetrieb und Speicherkosten der Claim-Struktur: Regel, Fassung 3 (Textteil)

**Auftrag:** der Projektinhaber, 01.12.2026 22:47: „Teste stattdessen einen echten Langzeitbetrieb mit vielen Schreib-, Such-, Lösch- und Neustartzyklen. Messe dabei auch die zusätzlichen Speicherkosten der neuen Claim-Struktur.“ Umfang A + B ohne C, entschieden von AIRust am 01.12. (<review-thread>).

**Fassung 3 ersetzt Fassung 2** (Liste `965aa8c5…`), Fassung 2 ersetzte Fassung 1 (Liste `c7cdc512…`). Gebaut wurde vorher nichts. Die Änderungen verlangte AIRust in <review-thread> am 01.12.

Fassung 3:
- S wird als größter zulässiger Wert gewählt, nicht als kleinster;
- die frisch geladene `old`-Kopie wird wie die `new`-Kopie beobachtet und verglichen;
- Umwälzung und Nachweisgrenze des Plateaus stehen im Bericht.

Fassung 2:
- Maß 0 als echte Leckprüfung;
- die Decke von Maß 1 wird nur berichtet, und die Prüfung lang − kurz entfällt;
- das Plateau innerhalb langer Prozesse kommt dazu;
- kein Lastgatter, stattdessen Anhalten per `SIGSTOP` bei fremden Messungen;
- die Schrittzahlen werden aus der Probe festgelegt.

**Fragen:**
- **A:** Bleibt `MemoryStore` über viele Schreib-, Such-, Lösch-, Wartungs- und Neustartzyklen korrekt, und wächst sein Heap dabei nicht?
- **B:** Was kostet die Claim-Struktur aus 0.6.10 (H1b) an Heap, gegenüber 0.6.9 und insgesamt?

Es wird keine Zeit gemessen. Laufzeiten stehen nur beschreibend in den Protokollen. Sie dienen außerdem der Schrittwahl und den Startentscheidungen des Treibers.

## Stände

- `old` = `v0.6.9` (Tag `0453da6e` → `9a2e2f9cdf17be266ee87165eea710f936d5f190`), Quelle `src-old/`.
- `new` = `v0.6.10` (Tag `a2c3d19a` → `1cd5ac627037dc91ece22618ba0a464d65b09b86`), Quelle `src-new/`.
- Beide werden per `git archive '<tag>^{commit}'` entpackt (`identities.txt`). `work-0.6.11` hat in `src/memory.rs`, `src/versioning.rs`, `src/index.rs` und `src/index/` blobgleich denselben Stand wie `v0.6.10`. Das Ergebnis gilt auch für den Zweig, solange dort diese Dateien unverändert bleiben.
- Zwischen den Ständen unterscheiden sich nur `src/memory.rs` (Claim-Index aus H1b, `to_json_with_limit`, `DEFAULT_SNAPSHOT_BYTES`) und `src/versioning.rs` (`safe_purge_horizon`, `to_json_with_limit`).

## Programm

`bench/src/main.rs`, ein Laborprogramm mit beiden Ständen als umbenannte Abhängigkeiten (`airust_old`, `airust_new`, je nur `memory`).
- Dazu `serde_json` und `dhat =0.3.3` als globaler Zähl-Allokator im Testmodus. Es schreibt keine dhat-Datei.
- Release mit thin LTO, eine Codegen-Unit, `--offline`, eigener Target-Ordner.
- Ein Faden. Die Operationen kommen aus SplitMix64 mit fortgeschriebenem Seed, erster Seed `0x50A1_2026_1201_0001`.

Befehle:
- `init RUN S`: drei leere Store-Paare (`report`, `reject`, `supersede`), jeweils `old` und `new`, als Generation 0, mit der Schrittzahl `S` für kurze Prozesse;
- `work RUN N`: ein Prozess;
- `cost old|new MODE` und `costfile old|new DATEI`: Teil B.

**Store-Einstellungen**, in beiden Ständen gleich:
- `with_history_limit(256)`, `with_single_valued(["p0", "p1"])`;
- Politik je Paar `Report`, `Reject` oder `SupersedeOlder`;
- `with_tracked_id_limit(80_000)`, also das Vierfache des Zielbestands. Es wird nach jedem Laden neu gesetzt, weil die Grenze nicht im Snapshot steht.

**Heap-Zuordnung je Store** (neu in Fassung 2): Den Heap eines laufenden Stores kann man mitten im Prozess nicht per `drop` messen. Das Programm zählt ihn deshalb mit.
- **Startwert:** dhat-`curr_bytes`-Differenz beim Laden, ohne Quellkatalog.
- **Danach:** die Differenz jeder Operation, jedes Vergleichs (`observe`) und jedes Snapshots, abzüglich der Bytes des zurückgegebenen Texts bzw. der zurückgegebenen Liste (dhat zählt angeforderte Bytes, also die Kapazität).
- **Am Prozessende** muss dieser Zählwert byte-genau dem Wert entsprechen, den `drop` des laufenden Stores freigibt (`tracked_matches_live`). Sonst sind die Zwischenstände unbrauchbar (siehe Plateau).

### Ein Prozess (`work RUN N`)

0. **Grundwert für Maß 0:** Zuerst baut das Programm je Stand einen kleinen Bestand auf:
   - 20 `remember` mit Claims, Suche, `conflicts_for`, `forget`, Retention, Purge, `pin`, Einzelprobe;
   - Snapshot, Laden und `observe`.
   - Danach gibt es alles frei und merkt sich dhat-`curr_bytes` als Grundwert. So sind einmalige statische Belegungen bereits vor dem Grundwert entstanden.
1. **Laden:**
   - Alle sechs Stores werden aus den Dateien der Generation N geladen (`from_json_with_limits`, 64 MiB).
   - Geprüft wird `history_limit() == 256` und, dass `old` und `new` je Paar dieselben IDs haben.
   - Der Quellkatalog hat `s0`…`s94`; die Version wechselt mit N (`v2`, wenn `(k + N) % 4 == 0`). `s95`…`s99` fehlen.
2. **Schritte:** Kurze Prozesse haben `S` Schritte. Lang ist jeder fünfte Prozess (`N % 5 == 4`), mit 5 × `S`. Je Schritt und Paar läuft eine Operation, angewandt auf `old` und `new`. Je Paar läuft eine logische Uhr mit, die `now` liefert.

| Anteil | Operation |
| --- | --- |
| 30 % | `remember` mit neuer ID |
| 15 % | `remember` ersetzt eine lebende ID mit `Exact(Revision)`, zu 3 % absichtlich mit `Absent` (Konfliktfehler) |
| 5 % | `remember` mit einer früher gelöschten ID: `Exact` der Löschrevision, solange die ID verfolgt ist, sonst `Absent` |
| 12 % | `forget`, zu 2 % eine unbekannte ID, zu 3 % mit falscher Erwartung |
| 3 % | `pin` bzw. `unpin`; höchstens 400 angeheftete Einträge |
| 20 % | `search_with_status` mit 1–3 Wörtern, Limit 10, 1 oder 50 |
| 12 % | `conflicts_for` mit 1–3 Claims, mit oder ohne `excluding` |
| 3 % | Einzelprobe: `freshness`, `superseded_by`, `is_pinned`, `superseded_records`, `revision` |

   - Texte bestehen aus 5–40 Wörtern aus einem schiefen Vokabular von 3.000 Wörtern. Die Hälfte trägt ein eigenes Wort, dadurch wächst und schrumpft das Vokabular.
   - Quellen: 0–3, selten doppelt, was einen Eingabefehler erzeugt.
   - **Claim-Formen je `remember`:**
     - 20 % ohne Claims;
     - 25 % eindeutig;
     - 30 % geteilt (5.000 Subjekte, 4 Prädikate, 7 Objekte, 1 % negativ);
     - 25 % „heiß“ (200 Subjekte, nur die einwertigen `p0`/`p1`, 4 Objekte, ein Drittel negativ). Diese Form erzeugt laufend Konflikte, Ablehnungen und Ablösungsketten.
3. **Wartung:**
   - Alle 500 Schritte läuft `apply_retention` mit `max_records = 20.000` und `max_age = 50.000` Ticks. Jede fünfte Wartung ist ein Trockenlauf.
   - Nach jeder echten Wartung läuft `purge_forgotten` bis `new.versioned().safe_purge_horizon()`, bei `old` mit demselben Wert.
   - Vorher prüft das Programm diesen Horizont gegen eine eigene Rechnung aus `history()` und `sequence()` beider Stände.
4. **Zwischenstände** (nur lange Prozesse): nach je `S` Schritten, also 5 Mal, derselbe Abgleich wie in Punkt 6, ohne Freigabe der laufenden Stores. Je Store wird `tracked_heap / fresh_heap` festgehalten.
5. **Zielbestand:** Am Prozessende wird mit neuen `remember` aufgefüllt, dann läuft die Retention auf 20.000 mit Purge. Jeder Prozess endet in jedem Store bei genau **20.000 Datensätzen**, sonst ist er ein Fehler.
6. **Abgleich je Paar:**
   - Snapshot `new` per `to_json_with_limit(DEFAULT_SNAPSHOT_BYTES)`, `old` per `to_json`; beide müssen bytegleich sein.
   - `new` und `old` werden im selben Prozess je frisch aus dem eigenen Snapshot geladen. Verglichen werden Zeile für Zeile der laufende `new` mit dem frischen `new`, der laufende `new` mit dem laufenden `old` und der laufende `old` mit dem frischen `old`. Erst danach werden die Kopien freigegeben. Verglichen werden:
     - Zähler (`len`, `sequence`, `tracked_ids`, `history_len`, `history_limit`, Horizont, Politik);
     - je Datensatz Frische, `superseded_by`, `is_pinned`, `superseded_records` und Revision;
     - 166 feste `conflicts_for`-Proben (116 heiße, 50 geteilte);
     - 40 feste Suchen;
     - das Journal.
   - Gemessen werden `fresh_heap` (frisch geladener `new` bzw. `old`, per `drop`) und am Ende `live_heap` (laufender Store, per `drop`).
   - Die Snapshots werden atomar geschrieben (temporäre Datei, `fsync`, `rename`, `fsync` des Ordners), danach `state.json` und zuletzt `CURRENT`.
7. **Maß 0:** Nach der Ausgabe aller Werte sind alle Stores, Kopien, Puffer und das Operationsprotokoll freigegeben. `leak_residue_bytes` ist dann `curr_bytes` − Grundwert − Kapazität des fertigen Ausgabetexts.
8. **Ausgabe:** eine JSON-Zeile mit allen Werten je Store, den Zwischenständen, den Zählern je Operation und Ergebnis, kumulierten Löschungen, Schreibzahl, VmRSS und VmHWM, Heap-Spitze, beschreibenden Sekunden und `leak_residue_bytes`.

**Abweichung:**
- Jede Ungleichheit, auch in einem Zwischenstand, führt zu Exit 3 und `run/divergence-N.json`, mit Prozess, Seed, Paar, Schritt, Phase und beiden Texten bzw. der ersten abweichenden Zeile.
- Die Eingaben `gen-N` bleiben erhalten, ebenso `gen-(N+1)/oplog.jsonl`: eine Zeile je Operation mit vollem Op-Text und FNV-Prüfsumme des Ergebnisses. Daraus wird ein Regressionstest.
- Andere Fehler beenden den Prozess mit Exit 4, eine Panik mit 101.
- `Limit("tracked IDs")` ist ein gezählter Befund, kein Abbruch.

## Ehrliche Unabhängigkeit

- `old` ist nur für den Claim- und Konfliktweg (`conflicts_for`, Ablösung, `settle`, `superseded_*`) ein unabhängiges Orakel.
- Suche, Versionierung, Index, Retention und Snapshot-Format sind in beiden Ständen derselbe Code. Dort zeigt der Vergleich nur, dass das Verhalten gleich bleibt, nicht, dass es richtig ist.
- Der Abgleich gegen das Neuladen prüft, ob die laufenden Strukturen nach vielen Änderungen noch dem entsprechen, was aus dem Snapshot neu entsteht.
- `safe_purge_horizon` wird gegen eine eigene Rechnung aus der öffentlichen Journal-API geprüft.

## Schrittzahl `S` aus der Probe (`parameter.py`)

Die Werte kommen aus der Probe mit `S₀ = 1.000`, aus den Prozessen ab Nummer 1 und einem langen Prozess:
- `c`: Median der Arbeitssekunden je Schritt;
- `F`: Median von Gesamtdauer minus Arbeitssekunden;
- `K`: Median der Sekunden je Zwischenstand;
- `r`: Median über die Prozesse vom kleinsten Wert der drei Paare für entfernte Datensätze je Schritt.

Vorhersage für ein Kandidaten-`S`:
- kurz `F + c·S`, lang `F + 5·c·S + 5·K`, Mittel `(4 · kurz + lang) / 5`;
- Prozesse in 4 Stunden `P = 14.400 / Mittel`;
- Einschwingprozess `ceil(40.000 / (r · 1,8 · S)) + 1`.

Gewählt wird unter den Vielfachen von 500 zwischen 500 und 50.000:
- **Stufe 1:** das **größte** `S` mit `P ≥ 100` und Einschwingprozess ≤ `P / 3`;
- **Stufe 2**, nur wenn Stufe 1 leer ist: das größte `S` mit `P ≥ 45` und derselben Einschwingbedingung;
- gibt es keines, startet nichts, und ich melde es AIRust.

Grund (AIRust): Mindestens 100 Neustarts bleiben, und lange Prozesse sollen den Bestand ein- bis mehrfach umwälzen, damit das Plateau ein echter Dauerzustand ist. Bei kleinem `S` würde fast nur der Neustart geprüft.

Ergebnis: `params.json` (`short_steps`, Stufe, Vorhersagen einschließlich der vorhergesagten Umwälzung eines langen Prozesses), Rechnung mit allen Kandidaten in `probe/parameter-rechnung.json`. Das Verhältnis 5 : 1 bleibt.

## Treiber (`driver.py`)

**Start** aus `local-lab/soak1/`, losgelöst und ohne Sitzung:

```
setsid nohup nice -n 19 uv run --offline --no-project python -I driver.py \
  2026-12-02T00:45 2026-12-02T02:30 2026-12-02T05:05 2026-12-02T05:15 2026-12-02T05:30 \
  > driver.out 2>&1 < /dev/null &
```

**Startbedingungen**, alle 15 s geprüft und alle 5 min protokolliert (`driver.log`, `progress.json`). Beim Öffnen werden sie mit dem Hoststand in `start-gate.json` festgehalten:
- `freigabe-text.txt` liegt vor. Ich lege die Datei erst an, wenn AIRust diesen Textteil bestätigt hat, mit seinem Wortlaut und der Prüfsumme der Liste.
- **Rusterpret ist fertig.** Entweder liegt `rusterpret-ende.txt` vor (seine Endmeldung, von AIRust abgelegt) und kein `measure.py` mit `rusterpret` läuft. Oder es ist nach 00:45 und seit 15 Minuten am Stück lief kein solches `measure.py`.
- Es läuft kein fremdes `measure.py`.
- Es gibt keine `testctl`-Sperre in `airust` und `airust-opt`.
- `probe/PROBE.json` hat `"green": true`, und `params.json` liegt vor.
- Jede Datei aus `frozen.sha256` und den Manifesten hat ihre Prüfsumme.
- Ein Lastgatter gibt es nicht. Ist es 02:30 vorbei, ohne dass alle Bedingungen erfüllt sind, startet nichts, und SOAK1 wandert in die nächste Nacht.

**Schutz fremder Messungen:**
- Ein Wächterstrang prüft alle 5 s, ob irgendein fremdes `measure.py` läuft. Wenn ja, hält er alle laufenden A- und B-Prozesse per `SIGSTOP` an; ist es weg, setzt er sie per `SIGCONT` fort.
- Protokolliert wird das in `pauses.jsonl` und `driver.log`.
- Neue Prozesse starten nicht, solange angehalten ist oder ein fremdes `measure.py` läuft.
- Pausen zählen nicht als Laufzeit (`active_seconds`), die Endzeiten bleiben hart.

**Ablauf** nach dem Öffnen:
- **Teil A:** `init run S`, dann Prozess für Prozess.
  - Ein Prozess startet nur, wenn er nach dem 1,5-Fachen der längsten bisherigen aktiven Dauer seiner Art vor 05:15 endet. Vor der ersten Dauer gilt die Vorhersage aus `params.json`.
  - Nach 05:05 startet keiner mehr. Um 05:15 wird ein laufender Prozess beendet und nicht gewertet.
  - Nach jedem erfolgreichen Prozess löscht der Treiber die vorletzte Generation.
- **Teil B1** läuft gleichzeitig mit A in einem zweiten Strang: `cost` für 4 Modi × 2 Stände, je bis 900 s.
- **Teil B2** nach A: `costfile` für die drei Paare × 2 Stände auf der letzten vollständigen Generation.
- **Hartes Ende 05:30:**
  - Ein Wächterstrang schreibt `progress.json` und beendet die eigene Prozessgruppe per `SIGKILL`.
  - Der Treiber prüft beim Start, dass er Anführer seiner Sitzung ist.
  - Nur die Endzeiten beenden den Lauf, nie ein Messergebnis.
  - Eine Abweichung oder ein Absturz hält Teil A an; das ist ein Befund. B2 läuft danach auf der letzten vollständigen Generation.
- Kein Wiederholen. Ein vorhandener `run/`-Ordner verhindert jeden Start.

## Auswertung (`auswerten.py`), vorab festgelegt

**Korrektheit (A):**
- „keine Abweichung gefunden“, wenn kein Prozess Exit 3 hat, keiner mit Exit ≠ 0 vorzeitig endet, jeder Store bei 20.000 Datensätzen endet und jeder Snapshot unter 64 MiB bleibt.
- Sonst: „Abweichung gefunden“ bzw. „Fehler“.
- Begrenztes Suchen heißt „in X Prozessen keine Abweichung gefunden“, nicht „korrekt“.
- `TrackedIdLimit`-Befunde werden gezählt.

**Einschwingpunkt:** der erste Prozess, nach dem in jedem Paar kumuliert mindestens 2 × 20.000 Datensätze entfernt sind (durch `forget` und Retention). Gewertet werden die Prozesse danach.

**Mindestdaten:** 30 eingeschwungene Prozesse, davon mindestens 5 lange und 5 kurze. Sonst ist das Speicherurteil „nicht entscheidbar“.

**Maß 0, Rest nach vollständiger Freigabe** (`leak_residue_bytes`, je Prozess): Er erfasst auch unerreichbaren Speicher, den Maß 1 nicht sieht.
- ≤ 64 KiB in jedem eingeschwungenen Prozess;
- |Median(lang) − Median(kurz)| ≤ 16 KiB.

**Plateau** (je Store):
- In jedem eingeschwungenen langen Prozess liegt der letzte Zwischenstand von `tracked_heap / fresh_heap` höchstens 0,02 über dem vorletzten. Der Mehrspeicher des laufenden Stores muss also zu einem festen Wert kommen.
- Nur verwertbar, wenn die Heap-Zuordnung in allen eingeschwungenen Prozessen byte-genau stimmt. Sonst ist das Urteil „nicht entscheidbar (Zuordnung)“.
- **Im Bericht je Store und langem Prozess:**
  - Umwälzung bis zum vorletzten und bis zum letzten Zwischenstand (im Prozess entfernte Datensätze / 20.000);
  - Nachweisgrenze des Tests in Byte je Schritt (0,02 × `fresh_heap` / `S`).
  - Liegt die Umwälzung bis zum vorletzten Zwischenstand unter 1,0, steht dort ausdrücklich, dass das Plateau nicht erreicht werden konnte.
- Verfehlt ein Prozess die Grenze, ist das ein Befund mit Einzelwerten. Die Regel wird danach nicht nachgebessert.

**Maß 1** (`live_heap / fresh_heap` am Prozessende), je Store:
- **Steigung** über die kurzen eingeschwungenen Prozesse: Gerade nach kleinsten Quadraten über die Endzeit in Stunden; Steigung × Dauer vom ersten bis zum letzten eingeschwungenen Prozess ≤ 1 % des Mittels.
- **Die Decke wird nur berichtet** (Maximum, Median). Werte über 1,30 werden eigens aufgeführt und kommentiert. Grund: Unterfüllte B-Baum-Knoten nach Löschungen (std hält Knoten ab `MIN_LEN` 5 von 11) können einen laufenden Baum ohne Leck um etwa ×1,2 größer machen als den frisch geladenen (aufsteigend eingefügt, etwa 55 % voll). Das ist aus dem Knotenlayout gerechnet, nicht gemessen.

**Maß 2**, frischer Heap je Datensatz (`fresh_heap / 20.000`), je Store: Steigung über die Laufzeit wie bei Maß 1, hochgerechnet ≤ 1 % des Mittels. Gemessen wird nur ein Anstieg, ein Rückgang wird berichtet.

**Urteil Speicher:**
- „kein Befund“, wenn Maß 0, Plateau, Steigung von Maß 1 und Maß 2 in allen sechs Stores halten;
- sonst „Befund“ mit Liste;
- bei zu wenigen Daten oder ungenauer Zuordnung „nicht entscheidbar“ mit Grund.

**Beschreibend:** VmRSS und VmHWM (durch die dhat-Buchführung erhöht, kein Speichermaß des Stores), verfolgte IDs, Journallänge, Snapshotgröße (Spanne), Zähler je Operation, Purges, Ablösungen und Konflikte, Pausen.

## Teil B · Speicherkosten der Claim-Struktur

**Messpunkte:**
- `cost`: Bestände wie `examples/memory_benchmark` bzw. die H1b-Messung, mit 100.000 Datensätzen:
  - `r{i:06}`, Quelle `s{i%1000}`;
  - Claims `subject{(4i+k) % 50.000}` bzw. eindeutig;
  - Politik `Report`, für `memory4s` `SupersedeOlder`;
  - `p0`/`p1` einwertig, `history_limit` 0.
  - Gezählt werden `built_heap` (aufgebauter Store, beschreibend) und `fresh_heap` (frisch aus dem Snapshot geladen). Der Snapshot muss in beiden Ständen gleich sein (FNV und Länge).
- `costfile`: die drei eingeschwungenen Snapshots am Ende von A, je in `old` und `new` frisch geladen.

**Ergebnis**, ohne Gate:
- **Kosten der neuen Claim-Struktur:** `new − old` je Datensatz und je Claim, für `memory0`, `memory4`, `memory4u`, `memory4s` und die drei eingeschwungenen Bestände.
- **Kosten der Claims insgesamt** je Stand: `memory4 − memory0` je Datensatz und je Claim.
- **Daneben die beiden bisherigen Angaben, ausdrücklich so bezeichnet:**
  - etwa **289 B** je Datensatz mehr in `memory4u`, **gemessen als RSS** in der H1b-Messung (CHANGELOG 0.6.10);
  - etwa **264 B**, **vor diesem Lauf geschätzt** (AIRust, 30.11.).
- dhat zählt den Heap ohne Allokator-Verschnitt; RSS enthält ihn. Die Werte sind deshalb nicht gleichartig.

## Probe vor dem Einfrieren (`probe.py`, ohne Zeitnahme)

Erst nach Rusterprets Ende:
1. Bau mit Protokoll. Rein übersetzungsbedingte Korrekturen (Typen, Importe, Leihen) ohne Wirkung auf Mischung, Prüfungen, Grenzen und Gatter sind erlaubt. Ihr Diff kommt ins Probeprotokoll und in den Freeze (AIRust, 01.12.).
2. `pruefe_auswertung.py`: Attrappen für die Auswertung. Erwartet wird:
   - sauber → kein Befund;
   - Drift 2 % → Befund;
   - Restheap 100 KiB → Befund;
   - lang − kurz 20 KiB → Befund;
   - Plateau +0,03 → Befund;
   - Decke 1,35 → kein Befund, aber aufgeführt;
   - ungenaue Zuordnung → nicht entscheidbar;
   - Abweichung → Abweichung gefunden;
   - zu wenig Daten → nicht entscheidbar;
   - falscher Zielbestand → Fehler;
   - abgebrochener Endprozess → nicht gezählt;
   - Kostenarithmetik.
3. Etwa 5 Minuten `init` mit `S₀ = 1.000` und `work`: alle Exit 0, `CURRENT` schreitet fort, Zielbestand und Zuordnung stimmen, Restheap und Dauern werden berichtet.
4. Ein langer Prozess auf einer Kopie der letzten Generation als Prozess 4: 5 Zwischenstände bei 1.000…5.000 Schritten, Zuordnung genau.
5. Eingespeiste Abweichung (`work … inject=5`) auf einer Kopie: Erwartet werden Exit 3, `divergence-2.json`, unveränderte Eingaben und das Operationsprotokoll.
6. `cost old|new memory4u` (parallel zu 3) und `costfile` auf der Probe-Generation.
7. Wächter: `sleep`-Kind mit einem Attrappen-`measure.py` von 25 s. Erwartet werden der Zustand `T` während der Attrappe, danach `S`, und protokollierte Pausen.
8. Ein Treiberlauf als Kopie in `probe/driver/` mit Zeiten im Minutenabstand (Startgatter, Sitzungsprüfung, `init`, Startentscheidung, B2, Ende `done`).
9. Hartes Ende: Treiberkopie mit Ende in 20 s und einem `sleep`-Kind in derselben Prozessgruppe. Danach muss das Kind weg sein und `progress.json` `hard end` zeigen.
10. `probe/PROBE.json` mit `green` und den Einzelergebnissen. Danach `parameter.py` → `params.json`.

**Danach einfrieren:** `frozen.sha256` über diesen Textteil, dazu:
- Programm (`bin/soak1`), `bench/Cargo.lock` und Bauprotokoll;
- `probe/PROBE.json`, Probeprotokoll, `params.json` und `probe/parameter-rechnung.json`;
- die Manifeste `src-old.sha256` und `src-new.sha256` (je eine Zeile pro Datei der entpackten Stände), geprüft gegen einen frischen `git archive` des Tags.

Der Treiber prüft die Manifeste mit.

## Grenzen

- Ein Host, synthetische Arbeitslast, ein Faden, keine Nebenläufigkeit. Es gibt keine Abstürze mitten im Schreiben. Die atomaren Dateien gehören zum Messaufbau, nicht zum Produkt.
- Der Heap wird mit dhat gezählt. Zeiten sind unter dhat nicht aussagekräftig und werden nicht gewertet.
- Maß 0 sieht nur Speicher, der über den globalen Allokator läuft.
- Wie viele Prozesse in die Nacht passen, steht erst nach dem Lauf fest. Bei zu wenigen ist das Speicherurteil „nicht entscheidbar“.
- Ob die Suche nach langen Wechseln langsamer wird, beantwortet SOAK1 nicht. Das bleibt ein eigener späterer Schritt (eingeschwungener Snapshot gegen einen frisch gebauten Bestand gleichen Inhalts, ruhiges Fenster, eigene Regel).
