# OPT-13 · Messregel 2 (letzte Reihe für Commit 2, Entwurf zur Prüfung durch AIRust)

## Warum eine zweite Regel

- Die Reihe nach Regel `4d32289d…` (A = `eb4f610`, B = `d97e599`) hat das Kostengate verfehlt. Die erste Chat-Anfrage direkt nach `add_training_data` lag bei B/A ×1,151 und ×1,228 (1.000) sowie ×1,164 und ×1,226 (100.000), jeweils M und T.
- **Lesart von AIRust (30.11. 05:33), nicht isoliert:**
  - Schon im alten Stand ist die Chat-Anfrage nach dem Plattenzugriff von `add_training_data` doppelt so langsam wie nach `add_knowledge`.
  - In B startet sie direkt nach rund 121,6 ms Wartezeit auf die Platte. In A liegt dazwischen der Neuaufbau, der den Kern wieder hochtaktet.
  - Die Klammer verglich die Arme also in verschiedenen Maschinenzuständen.
- **Entscheidung von AIRust:**
  - Die Klammer wird nach dieser verfehlten Reihe geändert: Zwischen Einfügen und Chat-Anfrage liegt in allen Armen eine feste Pause von 200 ms außerhalb der Uhr.
  - Die unmittelbare Chat-Anfrage wird weiter gemessen, aber nur berichtet.
  - Hält B die Kostengrenze auch so nicht, ist Commit 2 als Negativergebnis geschlossen.
  - Diese Reihe ist die letzte, sie wird nicht wiederholt.
- **Alles Übrige** gilt wie in `4d32289d…` (`../messung/MESSREGEL.md`, unverändert aufbewahrt).

## Stände

- **A = `eba8ef7`** (WEBKB1, `opt/WEBKB1`, eingefroren). `src/web` ist dort zeilengleich mit dem Releasestand `8b7f665` auf `work-0.6.9`; das hat AIRust am 30.11. um 07:32 festgestellt. Nach WEBKB1 schreiben beide Einzelrouten auf die Platte.
- **A2** = bytegleiche Kopie des A-Programms als Kontrolle.
- **B = `bb79174`** (`opt/OPT-13-v2`): Commit 2 aus `d97e599`, neu aufgesetzt auf `eba8ef7`. `store_example` schreibt in die Datenbank, hängt das Beispiel an alle Agenten an (`append_all`) und legt es danach in die Wissensbasis.
- Quellen per `git archive` in `src-a`/`src-b`.
- **Messprogramm:**
  - `bench-a`/`bench-b` aus `../messung/` mit gleicher `Cargo.toml` und `Cargo.lock`. `Cargo.toml` und `Cargo.lock` des Repos sind seit `eb4f610` unverändert.
  - Einzige Änderung am Programm: Die Modi `run` und `oracle` nehmen eine Pause in ms als sechstes Argument. Sie wird mit `tokio::time::sleep` zwischen dem Ende des Einfüge-Handlers und dem Beginn der Chat-Anfrage abgewartet, außerhalb der Uhr, und als `pause_ms` in der Ausgabe vermerkt.
  - Release mit thin LTO und einer Codegen-Unit, `--locked --offline`, getrennte Target-Ordner.

## Ausgangszustand

- Wie in Regel 1: je Größe 1.000 und 100.000 Beispiele, gleiche synthetische Zeilen.
- **Neu:** Die Vorlagen werden mit dem A-Programm (`prepare`) erzeugt. Sie tragen damit bereits den Reparaturschlüssel von WEBKB1, und beim Öffnen entsteht kein zusätzlicher Schreibzugriff.

## Reihen

1. **Gate-Reihe `run`, Pause 200 ms:**
   - 15 Runden, 4 Zellen, Arme `rotate([A, A2, B], r)`, Zellen um r rotiert.
   - Je Prozess K Zyklen (30 bei 1.000, 6 bei 100.000). Je Zyklus: Einfügen (Uhr nur um den Handler), dann 200 ms Pause außerhalb der Uhr, dann die erste Chat-Anfrage (Uhr nur um den Handler).
   - Insgesamt 180 Prozesse.
2. **Nur berichtet, Reihe `immediate`, Pause 0 ms:**
   - Dieselbe Klammer wie in Regel 1 (Chat-Anfrage unmittelbar nach dem Einfügen).
   - 5 Runden, gleiche Rotation, 60 Prozesse.
   - Kein Gate.
3. **Nur berichtet, wartender Chat (`parallel`):**
   - Wie in Regel 1, 6 Runden, 72 Prozesse.
   - Kein Gate.

Signiert wird je Zyklus wie in Regel 1, einschließlich der `id` der Einfügeantwort. Das Orakel stammt aus A ohne Zeitnahme. B muss in allen vier Zellen damit übereinstimmen, mit Pause 0 und mit Pause 200. Das wird vor dem Einfrieren geprüft.

## Auswertung (`auswerten.py`)

- **Kennzahlen:** Wie in Regel 1, aber nur aus der Gate-Reihe: je Prozess Median und p95 (Rang `ceil((K−1)·0,95)`), M = Median der Prozessmediane, T = Median der Prozess-p95, Quotienten ungerundet.
- **Vollständigkeit:** feste vier Zellen, je Arm genau:
  - 15 `run`-Prozesse mit den Runden 0–14 und je K Werten;
  - 5 `immediate`-Prozesse mit den Runden 0–4 und je K Werten;
  - 6 `parallel`-Läufe mit den Runden 0–5.
  - Die Zählungen stehen in `summary.json` unter `completeness`.
- **Korrektheit:** Eine abweichende Signatur, ein fehlgeschlagener Prozess, ein abgelaufenes Zeitlimit (900 s), eine Ausgabe ohne JSON oder eine fehlende Probe schließt eine Annahme aus. Die Reihe läuft dann weiter, ist aber nicht entscheidbar.
- **Kontrollband:** A2/A in [1/1,10; 1,10] für M und T, Einfügen und Chat, in jeder Zelle.
- **Kostengate in allen vier Zellen:** B/A ≤ 1,10 für M und T, Einfügen und Chat nach der Pause.
- **Gewinn je Zelle (Einfügen):** M(B) < M(A), und der Prozessmedian von B ist in mindestens 13 von 15 Runden kleiner.
- **Annahme:** vollständig, korrekt, Kontrollband und Kostengate erfüllt, und der Gewinn steht in beiden Zellen mit 100.000.
- **Bericht:**
  - jede Verlangsamung und alle Quotienten;
  - die schnelleren Runden;
  - aus `immediate` M, T sowie B/A und A2/A je Zelle;
  - aus `parallel` die Mediane.

## Vor dem Einfrieren geprüft (ohne Zeitnahme, 30.11.)

- **Programme:**
  - `bin/a` und `bin/a2` bytegleich (`729a3b5c…`), `bin/b` = `6362a2e2…`.
  - Gebaut mit `--release --locked --offline` in `target-a`/`target-b`, Protokolle in `build-a.log` und `build-b.log`.
- **Vorlagen mit `bin/a prepare`:**
  - 946 bzw. 99.946 Zeilen in `training_data`, mit den 54 eingebetteten also 1.000 bzw. 100.000.
  - Der Schlüssel `internal.bot_marks_repaired` ist vorhanden.
  - Prüfsummen in `templates.sha256`.
- **Orakel:** A und B, je mit Pause 0 (`oracle/`) und 200 (`oracle/pause200/`), haben in allen vier Zellen über alle 30 bzw. 6 Zyklen identische Signaturen.
- **Wartender Chat:** In allen acht Kombinationen aus Route, Größe und Arm ist die Signatur gleich dem ersten seriellen Zyklus. Die Reihenfolge ist also belegt.
- **`measure.py` mit Attrappen:**
  - Die Gate-Reihe übergibt `<K> 200`, `immediate` übergibt `<K> 0`, `parallel` nur Arm, Vorlage und Route.
  - Der Orakelabgleich greift in allen drei Reihen.
- **`auswerten.py` an künstlichen Beständen:**
  - Eine langsamere `immediate`-Reihe (×1,2) wird nur berichtet.
  - Eine fehlende `immediate`-Probe macht die Reihe nicht entscheidbar.
  - Ein verfehltes Kostengate in der Gate-Reihe verhindert die Annahme.

## Ablauf und Grenzen

- **Start:** nur nach Bestätigung dieser eingefrorenen Fassung durch AIRust in 982fbe51 und einem eigenen „frei zum Messen“ für diese Reihe aus dc2b2f25. Das Skript startet nicht, solange `<repository>/.testctl/lock` existiert.
- **Laufzeit:** geschätzt 30–40 Minuten. Grundlage sind 17 Minuten für 252 Prozesse in Regel 1, dazu 60 Prozesse und die Pausen.
- **Gültigkeit:** synthetische Bestände, dieser Host mit Magnetplatte.
- **Miri:** SQLite schließt Miri aus.
