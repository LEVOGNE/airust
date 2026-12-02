# OPT03 Stufe 3 · Vorstudie Postings: Regel, Fassung 3 (zur Bestätigung, noch nicht eingefroren)

**Frage:** Gibt es für die Postings eine Speicherform, die reines Anhängen deutlich beschleunigt, Lesen, Ersetzen und Einfügen in der Mitte nicht verteuert und deutlich weniger Heap braucht?

**Plan:** `../VORSTUDIE-POSTINGS.md`. Das Produkt wird nicht geändert, es handelt sich um eine reine Mikrostudie.

**Fassung 3 ersetzt Fassung 2** vor jeder Probe. Fassung 2 liegt in `fassung-2/`; sie wurde nie eingefroren und nie gemessen. Fassung 1 (`a1742e34…`) liegt in `fassung-1/`. Die Änderungen hat AIRust am 02.12. in <review-thread> verlangt bzw. entschieden. Der Wunsch kam vom Release-Thread nach UPSERT1 Schritt 2: reines Anhängen beschleunigen, ohne Lesen, Ersetzen oder Einfügen in der Mitte zu verteuern.
- drei neue Schreibzellen je Korpus (Anhängen, Anhängen an lange Listen, Ersetzen);
- neue Grenzen;
- neue Form `seq_tree` mit modelliertem Schreiben;
- eine reihenfolgeunabhängige Prüfsumme;
- Fallnamen nach Nennfrequenz;
- Attrappen für `measure.py` und `auswerten.py`;
- äußere Termtabelle als `HashMap<Arc<str>, P>` wie im Produkt (`src/index.rs:445`); bis 07:59 war sie eine `BTreeMap<String, P>`;
- Sperrprüfung in `airust` und `airust-opt`.

**Behobener Fehler aus Fassung 1/2:** Im Korpus `long_documents` hieß der größte Lesefall `iterate_df5000` (df auf die Dokumentzahl gekappt). `auswerten.py` erwartete aber überall `iterate_df10000` und wäre an echten Daten abgebrochen. Jetzt tragen die Fälle die Nennfrequenz (`iterate_df10000`), der Term bleibt `df05000`.

**Vorabbefund ohne Zeitnahme** (Heapmodus, 01.12. und 02.12.): `tree` 48,2 B je Posting, `pairs` ×0,645. Das ist eine Zählung, kein Ergebnis.

## Programm

`src/main.rs`: nur std und `serde_json`, `dhat` 0.3.3 nur mit dem Feature `heap`. Release mit thin LTO, eine Codegen-Unit, `--offline --locked`.
- `bin/timed`: Zeit- und Orakelmodus.
- `bin/heap`: Heapmodus mit `dhat`.

**Formen** (Lesewege nachgebildet nach `4377b73`: `src/index.rs`, `src/index/cursors.rs`):
- `tree` = `BTreeMap<Arc<str>, usize>` je Term, wie heute.
- `pairs` = sortierter `Vec<(Arc<str>, u32)>`; Einfügen und Entfernen per `partition_point` und Verschieben.
- `seq_tree` (neu, AIRust) = je Term `BTreeMap<u32, u32>`.
  - Der Schlüssel ist ein Einfüge-Ordinal, fortlaufend vergeben und nie neu nummeriert. Dazu gehören eine Tabelle Ordinal → ID und ein Register ID → Ordinal (`BTreeMap<Arc<str>, u32>`), beides einmal je Index.
  - Ein neues Dokument bekommt beim Einfügen einmal je Dokument das nächste Ordinal. Auch eine ID mitten im Bestand ist damit ein Anhängen.
  - Entfernen läuft über das Ordinal; danach wird das Dokument aus dem Register gelöscht, der Tabellenplatz bleibt.
  - Ersetzen behält das Ordinal.
  - Gelesen wird in Ordinal-Reihenfolge, mit demselben Vorwärts-Cursor (Neupositionieren nach 32 Fehlschritten).
- `ordinal_pairs` = `Box<[(u32, u32)]>` mit Ordinaltabelle in ID-Reihenfolge, wie in Fassung 2. Schreiben ist nicht modelliert; die Form wird nur berichtet.

**Äußere Termtabelle wie im Produkt:** `HashMap<Arc<str>, P>` mit dem Standard-Hasher, Zugriff per `&str`. Jede Schreiboperation je Term sucht dort zuerst; damit ist die Laborschleife so zusammengesetzt wie die Postings-Schleife des Produkts, aus deren Anteil die Grenzen hergeleitet sind. Die Tabelle entsteht vor dem Heap-Messpunkt und zählt nicht mit.

**Aufbau wie im Produkt:** `tree`, `pairs` und `seq_tree` werden über ihren Schreibweg gefüllt, Dokument für Dokument in ID-Reihenfolge und je Dokument Term für Term. `ordinal_pairs` wird als exakter `Box` gesammelt.

**Lesewege je Anfrage:**
- Kandidaten sammeln: ein Term → Durchlauf; zwei Terme → Zusammenführen; mehr Terme → Heap aus Cursoren. Verglichen wird in der Schlüsselordnung der Form, also ID-Text bzw. Ordinal.
- Danach je Term die Häufigkeiten der Kandidaten mit dem Vorwärts-Cursor.
- **Prüfsumme** (Fassung 3, reihenfolgeunabhängig): Kandidatenzahl + Summe der Häufigkeiten, verknüpft mit einem XOR über FNV-Hashes aller Kandidaten-IDs. Jede Form berührt damit jede Kandidaten-ID einmal, wie das Produkt beim Nachschlagen der Dokumente.

**Korpora:** `base` (20.000 × 40), `long_documents` (5.000 × 160), `more_documents` (80.000 × 10). Vokabular 2.000 Wörter, Generator wie OPT-03 Stufe 1. Zusatzterme mit Dokumentfrequenz 1, 10, 100, 1.000 und 10.000 (höchstens die Dokumentzahl); `more_documents` zusätzlich `dfall` in allen 80.000 Dokumenten.

## Fälle (13 je Korpus)

**Lesen (8):**
- `iterate_df{1,10,100,1000,10000}`: eine Anfrage aus einem Zusatzterm;
- `collect_w{1,3,32}`: je 64 sortierte, entdoppelte Anfragen aus dem Vokabular.

**Schreiben (5):** Alle Operationen werden vorab als Dokumentoperationen erzeugt; gemessen wird nur deren Anwendung. Der Ordinalaufwand von `seq_tree` (Register nachschlagen bzw. vergeben) liegt im gemessenen Teil.

| Zelle | Inhalt | gemessen | Grenze Form/`tree` |
|---|---|---|---|
| `write_insert_remove` | 1.000 neue Dokumente, IDs `doc-NNNNNNNa` über den Bestand verteilt, je 40 Terme; einfügen, dann entfernen | ns je Dokument | ≤ 1,10 |
| `write_high_df` | dieselben, plus häufigster Zusatzterm, in `more_documents` auch `dfall` | ns je Dokument | ≤ 1,10 |
| `write_append` | 1.000 neue Dokumente, IDs hinter allen vorhandenen (`doc-z000000…` aufsteigend), je 40 Terme | nur das Einfügen, ns je Dokument; das Entfernen in umgekehrter Folge läuft ungemessen | **≤ 0,85** |
| `write_append_high_df` | dieselben, plus Zusatzterm bzw. `dfall` | wie oben | **≤ 0,85** |
| `write_replace` | 1.000 vorhandene Dokumente über den Bestand verteilt bekommen neue Terme (alte Postings entfernen, neue einfügen), danach wird zurückersetzt | ns je Ersetzung (Runde / 2.000) | ≤ 1,10 |

**Einordnung der Grenzen (AIRust):**
- **Konservativ gegen `seq_tree`:** Register und Ordinaltabelle liegen in der gemessenen Zeit und im Heap. Im Produkt entspräche das Register der ohnehin vorhandenen Dokumenttabelle.
- **Lesen nach Schreiben:** Die Lesezellen laufen nach den Schreibzellen, also auf Strukturen mit vielen Einfüge- und Löschrunden. Das gilt für alle Arme gleich.
- **Lesegrenze eher strenger als im Produkt:** Die Leseprüfsumme kostet je Kandidat weniger als das Nachschlagen der Dokumente im Produkt. Ein Mehraufwand der Form fällt also stärker ins Gewicht.

**Begründung der Grenzen (AIRust):**
- **Mitte und Ersetzen ≤ 1,10:** Die Postings-Schleife macht laut UPSERT1 höchstens 40 % eines `upsert` im langsamen Ausschnitt aus. +10 % in der Mikrozelle sind im Produkt also höchstens etwa +4 %.
- **Anhängen ≤ 0,85:** Ein Kandidat muss im Produkt mindestens 5 % p95 bringen. Bei 34–40 % Anteil braucht es dafür in der Mikrozelle 12,5–14,5 %.

**Zeitmessung je Fall:** 1 Aufwärmprobe und 31 gezählte Proben. Lesen: Wiederholungen je Probe einmal auf rund 20 ms geeicht, Ergebnis in ns je Anfrage. Schreiben: eine Runde je Probe, danach ungemessenes Zurücksetzen.

## Vor dem Einfrieren geprüft (ohne Zeitnahme, 02.12.)

**Bau:** 08:00 mit der `HashMap`-Termtabelle, Zeit- und Heapmodus, beide ohne Warnung. `bin/timed` = `acdeefa1…`, `bin/heap` = `b6a83233…`. Alle 12 Orakel- und 12 Heapdateien sind byte-gleich mit dem Vorlauf von 07:53, der noch die `BTreeMap`-Termtabelle hatte (`fassung-3a-vorlauf/`).

**Orakel** (`oracle/`, 4 Formen × 3 Korpora; erst alle Schreibfälle, dann alle Lesefälle):
- Die Leseprüfsummen sind in allen 8 Fällen und 3 Korpora für alle vier Formen gleich.
- Geänderte Einträge je Schreibfall, gleich für `tree`, `pairs` und `seq_tree`; zweite Runde gleich; Bestand danach wieder wie vorher:

| Zelle | base | long_documents | more_documents |
|---|---|---|---|
| `write_insert_remove` | 79.226 | 79.226 | 79.226 |
| `write_high_df` | 81.226 | 81.226 | 83.226 |
| `write_append` | 39.614 | 39.614 | 39.614 |
| `write_append_high_df` | 40.614 | 40.614 | 41.614 |
| `write_replace` | 162.700 | 390.976 | 105.416 |

  Die Werte der beiden alten Zellen entsprechen Fassung 2.

**Heap nur der Postings** (Plausibilitätsabgleich, kein Gate):
- `tree` 48,2 B je Posting in allen drei Korpora (wie Stufe 1);
- `pairs` ×0,645 / ×0,663 / ×0,655;
- `seq_tree` ×0,434 / ×0,408 / ×0,524, einschließlich Ordinaltabelle und Register (20.000 / 5.000 / 80.000 Einträge). Das Register wäre im Produkt teils schon durch die Dokumenttabelle vorhanden; es wird hier trotzdem voll gezählt.
- `ordinal_pairs` ×0,174 / ×0,168 / ×0,195.

**Attrappen** (nur Python, ohne Bau), beide am 02.12. grün:
- `pruefe_measure.py`: `measure.py` gegen Attrappen-Programme und Attrappen-Orakel.
  - Reihenfolge der 75 Zeitprozesse (`rotate` über Korpora und 5 Arme), 12 Heapprozesse;
  - alle passen zum Orakel;
  - fünf eingespeiste Fehler werden je genau einmal erkannt: falsche Schreibprüfsumme `write_append` bei `seq_tree` und `write_replace` bei `tree`, falsche Leseprüfsumme, unlesbare Ausgabe, Exit ≠ 0;
  - alle 87 Prozesse stehen im Index.
- `pruefe_auswertung.py`: `auswerten.py` an künstlichen Beständen mit 39 Zellen je schreibender Form.
  - Go mit beiden Formen;
  - Go nur über `seq_tree`;
  - `pairs` scheitert, `seq_tree` unklar → nicht entscheidbar;
  - beide scheitern → kein Go;
  - Anhängen 0,86 → kein Go;
  - Ersetzen 1,11 → kein Go;
  - Mitte 1,11 → kein Go;
  - Mitte 1,08 → Go, Zelle über 1,00 berichtet;
  - Heap 0,75 → kein Go;
  - Kontrolle 1,07 → nicht entscheidbar;
  - fehlender Prozess → unvollständig;
  - abweichendes Orakel → keine Urteile;
  - `ordinal_pairs` mit Lesen 1,2 → trägt nicht.

## Ablauf

- 5 Runden. Je Runde die Korpora in `rotate(Korpora, r)`, je Korpus die Arme direkt nacheinander in `rotate([tree, tree2, pairs, seq_tree, ordinal_pairs], r)`. `tree2` ist ein zweiter `tree`-Prozess als Kontrolle.
- Insgesamt **75 Zeitprozesse**, danach je Form und Korpus ein Heapprozess (**12**). Die Heapwerte sind deterministische Zählungen, keine Zeiten.
- Je Prozess:
  - Last vor und nach dem Lauf, Exit-Code, Zeitlimit 900 s;
  - Rohausgabe als eigene Datei;
  - Abgleich mit dem Orakel: alle Leseprüfsummen, geänderte Einträge aller modellierten Schreibfälle, „modelliert“ genau dann, wenn das Orakel Änderungen zeigt.
- Kein Wiederholen, keine Ausreißerentfernung.
- Start nur ohne `testctl`-Sperre in `airust` und `airust-opt`, mit AIRusts Bestätigung der eingefrorenen Liste und mit „frei zum Messen“ des Release-Threads, im Tagesfenster nach FLOAT1 und OPT14.
- **Geschätzte Laufzeit:** 20–30 Minuten, nach oben begrenzt durch 87 × 900 s Zeitlimit. Die Schätzung ist hochgerechnet: Die Prozesse sind in Fassung 3 größer als in Fassung 1/2 (5 Schreibzellen statt 2, 75 + 12 statt 60 + 9 Prozesse), dort waren 10–15 Minuten geschätzt.

## Auswertung (`auswerten.py`)

- **Schätzer:** Median je Prozess über 31 Proben, dann Median über die 5 Prozesse (Rang `ceil((n−1)·0,5)`).
- **Vollständigkeit:** je Arm und Korpus genau 5 verwertbare Prozesse mit allen Fällen, dazu alle 12 Heapwerte. Sonst ist die Reihe nicht entscheidbar. Ein Prozess mit abweichendem Orakel oder Exit ≠ 0 macht die Reihe ebenfalls nicht entscheidbar.
- **Kontrolle je Zelle** (Korpus × Fall): `tree2`/`tree` in [1/1,05; 1,05]. Eine Zelle außerhalb ist „unklar“.
- **Grenzen je Zelle:** Lesen ≤ 1,05; `write_insert_remove`, `write_high_df`, `write_replace` ≤ 1,10; `write_append`, `write_append_high_df` ≤ 0,85. Jede Zelle über 1,00 wird je Form aufgeführt.
- **Speicher:** gezählt werden nur die Postings-Strukturen (`postings_heap_bytes`, `dhat` vom leeren Index bis zum gefüllten).
  - Bei `seq_tree` gehören Ordinaltabelle und Register dazu, bei `ordinal_pairs` die Ordinaltabelle.
  - Termtabelle und Hülle zählen nicht.
  - Ziel: Form ≤ 0,70 × `tree` im Korpus `base`. Berichtet werden alle Korpora und für `pairs` zusätzlich der Wert nach `shrink_to_fit`.
- **Je schreibender Form** (`pairs`, `seq_tree`):
  - **Go**, wenn alle 39 Zellen in ihren Grenzen liegen, keine unklar ist und das Speicherziel erfüllt ist;
  - **Kein Go**, wenn eine Zelle mit gültiger Kontrolle die Grenze überschreitet oder das Speicherziel verfehlt wird;
  - sonst nicht entscheidbar.
- **`ordinal_pairs`:** nur „Lesen und Speicher tragen“ (alle 24 Lesezellen innerhalb, Speicherziel erfüllt) oder „tragen nicht“.
- **Gesamt:**
  - **Go**, wenn mindestens eine schreibende Form Go hat; der Bericht nennt die Form.
  - **Kein Go**, wenn beide schreibenden Formen kein Go haben. Dann ist OPT03 Stufe 3 geschlossen.
  - Sonst nicht entscheidbar.
- **Kein Arbeitsauftrag:** Auch ein Go ist keiner, auch nicht für `seq_tree`. Ein Produktumbau auf Ordinale wäre ein größerer Eingriff in `src/index.rs`. Darüber entscheidet AIRust danach mit eigenem Entwurf und eigener Regel: Signaturen gleich, p95 je Fall ≤ 1,10, Heap kleiner, `upsert` p95 ≤ 0,95.

## Grenzen

- Mikrostudie mit nachgebildeten Lese- und Schreibwegen, nicht der Produktcode. Ein Go erlaubt einen Kandidaten, es ist kein Gewinnnachweis.
- Der Rest der Suche (Rangfolge, Dokumenttabellen) bleibt außen vor.
- Dieser Host, synthetische Korpora.
- `seq_tree` modelliert keine Verdichtung der Ordinale; Tabellenplätze entfernter Dokumente bleiben belegt.
