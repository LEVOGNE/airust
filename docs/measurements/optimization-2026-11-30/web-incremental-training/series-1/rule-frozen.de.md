# OPT-13 · Messregel (Fassung zum Einfrieren)

Grundlage ist der Entwurf `../MESSREGEL-ENTWURF.md` (6b523849…, bleibt unverändert), geändert nach AIRust am 30.11.:
- 03:51: Zyklen je Prozess, Schätzer M/T, Kostengate in allen Zellen, Gewinn nur bei 100.000;
- 04:5x: `id` mitsignieren, Futures bis `Pending` pollen, nur der Handler in der Uhr, Orakel ohne Zeitnahme;
- 05:07: Vollständigkeitsprüfung in `auswerten.py`, Zeitlimit von 900 s je Prozess in `measure.py`.

Die erste eingefrorene Fassung (`frozen.sha256` 33e07824…) liegt unverändert in `fassung-1/`.

## Frage

Wie lange brauchen die beiden Webrouten `add_knowledge` und `add_training_data` für genau ein neues Beispiel, und wie lange dauert die erste Chat-Anfrage `/api/query` danach? Arbeit am TF-IDF-Normcache zählt zur Anfrage, wenn sie erst dort anfällt. Bei `add_training_data` gehört der synchrone Schreibzugriff auf die Datenbank (SQLite auf der Magnetplatte des Towers) ausdrücklich zur Messgröße.

## Stände

- A = `eb4f610`.
- A2 = bytegleiche Kopie des A-Programms (`bin/a2`, `cmp` gegen `bin/a`) als Kontrolle.
- B = `d97e599` (opt/OPT-13, eingefroren; Commit 1 `92dabcd`, Commit 2 `d97e599`).
- Quellen per `git archive` in `src-a`/`src-b`.
- Messprogramm `bench-a`/`bench-b`, gleicher Quelltext, nur der Pfad zu AIRust unterscheidet sich. Feature `web`, gleiche `Cargo.lock` (aus der Repo-Lockdatei abgeleitet), rustc 1.100.1, Release mit thin LTO und einer Codegen-Unit, `--locked --offline`, getrennte Target-Ordner.

## Ausgangszustand

- Je Größe 1.000 und 100.000 Beispiele, einschließlich der 54 eingebetteten, eine vorab erzeugte Datenbank (`templates/`, Prüfsummen eingefroren).
- Synthetische Zeilen i = 0 … in aufsteigender Ordnung: Eingabe „Wie erklärt projektPP das themaTTT im dokumentIIIIII?“ mit PP = i mod 31, TTT = i mod 251, IIIIII = i, dezimal mit führenden Nullen; Ausgabe „Beleg IIIIII“; Gewicht 1; Textformat; keine Metadaten.
- Jeder Prozess kopiert die Vorlage in einen eigenen temporären Ordner und öffnet sie über `Database::open`. Die Agenten entstehen wie in `ServerReset::agents` (Tfidf, Exact, Fuzzy, Context mit 5) auf den eingebetteten Beispielen. Danach baut `rebuild_kb_from_db_public` den Bestand aus eingebetteten Beispielen und Datenbank auf. Alle vier Standardagenten sind aktiv.

## Ein Prozess, mehrere Zyklen

- Zuerst eine ungezählte Anfrage „projekt03 thema014“, damit der Normcache benutzt ist.
- Danach K Zyklen, K = 30 bei 1.000 und K = 6 bei 100.000. Jeder Zyklus:
  1. **Einfügen.** Neues Beispiel „projekt07 thema042 zusatzbelegKK“ (KK = Zyklusnummer, zweistellig), Ausgabe „Neuer Beleg K“, Gewicht 1, Textformat. Gemessen wird nur der Aufruf des echten Handlers vom Eintritt bis zur Rückgabe, einschließlich Sperre und Datenbankzugriff. Anfragebau (`serde_json::from_value`, nötig wegen privater Felder) liegt vor der Uhr, die Umwandlung der Antwort in JSON dahinter.
  2. **Erste Chat-Anfrage.** Unmittelbar danach der Handler `query` mit „projekt07 thema042“, `add_context = false`, ohne `chat_id`, in derselben Messklammer.
- Signiert wird je Zyklus die vollständige Einfügeantwort einschließlich `id` sowie Antwort, Agent, aktive Agenten, Konfidenz und Metadaten der Anfrage.
- Das Orakel stammt vorab aus A im Modus `oracle` ohne Zeitnahme. B im selben Modus stimmt in allen vier Zellen damit überein (`oracle/`, vor dem Einfrieren geprüft).
- Prozessstart, Aufbau des Zustands und Signaturbildung liegen außerhalb der Uhr.

## Paarung

- Vier Zellen (Route × Größe).
- 15 Runden. In Runde r werden die Zellen um r rotiert und die Arme in der Reihenfolge `rotate([A, A2, B], r)` gestartet. Jeder Arm steht damit genau fünfmal an jeder Position. Ein frischer Prozess je Arm, Zelle und Runde, seriell, insgesamt 180 Prozesse.
- Je Prozess werden UTC, Last (loadavg und die zehn rechenintensivsten Prozesse) vor und nach dem Lauf, Exit-Code, Rohzeiten in Nanosekunden und der Signaturvergleich mit dem Orakel aufbewahrt (`runs.jsonl`).
- Zeitlimit 900 s je Prozess. Ein Prozess, der es überschreitet, wird beendet und als Fehlschlag aufbewahrt (`timed_out`, Exit-Code leer); ebenso eine Ausgabe, die kein JSON ist (`unparsable_stdout`). Die Reihe läuft weiter und ist dann nicht entscheidbar.
- Kein Wiederholen, keine Ausreißerentfernung.

## Wartender Chat (nur beschreibend)

- Je Arm, Zelle und Runde ein frischer Prozess, 6 Runden, gleiche Rotation, insgesamt 72 Prozesse.
- Ablauf im Prozess:
  1. Nach der ungezählten Anfrage hält eine Lesesperre den Zustand.
  2. Die echte Einfüge-Future wird genau einmal bis `Pending` gepollt, also bis sie auf die Schreibsperre wartet; danach die Chat-Future genauso. Ist eine der beiden nicht `Pending`, bricht der Prozess ab.
  3. Erst dann fällt die Lesesperre.
- Gemessen wird von der Freigabe bis zur fertigen Chat-Antwort.
- Beleg der Reihenfolge: Die Signatur muss gleich der seriellen Signatur des ersten Zyklus im Orakel sein. Liefe der Chat zuerst, fehlte das neue Beispiel.
- Berichtet wird der Median je Arm und Zelle, ohne Gate.

## Auswertung (`auswerten.py`)

**Kennzahlen:** Je Prozess Median und p95 der K Werte, getrennt für Einfügen und Anfrage. Das p95 ist der Wert am Rang `ceil((K−1)·0,95)` der aufsteigenden Werte; bei K = 6 ist das das Maximum. Je Arm und Zelle über die 15 Prozesse:
- M = Median der Prozessmediane;
- T = Median der Prozess-p95.

Quotienten werden ungerundet verglichen.

**Kontrollband:** A2/A muss für M und T, Einfügen und Anfrage in jeder der vier Zellen im Band [1/1,10; 1,10] liegen. Sonst ist die Reihe nicht entscheidbar.

**Korrektheit:** Eine abweichende Signatur, ein fehlgeschlagener Prozess oder eine fehlende Probe schließt eine Annahme aus.

**Vollständigkeit:** Entscheidbar ist die Reihe nur, wenn für jede der vier Zellen und jeden Arm genau 15 Prozesse vorliegen, je einer für die Runden 0 bis 14, jeder mit genau K Werten für Einfügen und Anfrage, und dazu genau 6 Läufe des wartenden Chats, je einer für die Runden 0 bis 5. Die Zellen sind fest vorgegeben, nicht aus den Daten abgeleitet. Die Zählungen stehen in `summary.json` unter `completeness`.

**Kostengate in allen vier Zellen:** B/A für M und T, sowohl für das Einfügen als auch für die erste Chat-Anfrage, höchstens 1,10.

**Gewinn je Zelle (Einfügen):** M(B) < M(A), und der Prozessmedian von B ist in mindestens 13 von 15 Runden kleiner als der von A derselben Runde.

**Annahme:** Korrektheit, Vollständigkeit, Kontrollband und Kostengate erfüllt, und der Gewinn steht in **beiden** Zellen mit 100.000 Beispielen. Die Zellen mit 1.000 Beispielen werden berichtet, entscheiden aber nicht. Dort kann der synchrone Schreibzugriff von `add_training_data` den eingesparten Neuaufbau überdecken.

**Bericht:** Jede Verlangsamung, alle Quotienten und die Zahl der schnelleren Runden je Zelle. Hinweis zu T bei `add_training_data` mit 100.000: Jeder Prozess kopiert die Datenbank frisch, der erste synchrone Schreibzugriff schreibt deshalb auch die kopierte Datei auf die Platte. T ist bei K = 6 das Maximum und zeigt bei B vermutlich genau diesen ersten Zyklus; das ist ein Effekt des Messaufbaus, nicht des Produkts. M ist davon nicht berührt.

## Ablauf und Grenzen

- **Start:** nur nach Bestätigung dieser eingefrorenen Fassung durch AIRust im Prüf-Thread 982fbe51. Laut AIRust gilt dann „frei zum Messen“ für diese eine Reihe, ausgeführt durch dc2b2f25. Das Skript startet nicht, solange `<repository>/.testctl/lock` existiert.
- **Synthetisch:** Ein Ergebnis gilt für diese synthetischen Bestände und diesen Host mit Magnetplatte.
- **Miri:** SQLite schließt Miri aus.
