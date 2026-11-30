# Messregel Schritt 1: Nachschlagen allein, Fassung 2 (beschreibend, kein Gate)

Fassung 1 liegt in `superseded-v1/`; unter ihr wurde nichts gemessen. Änderungen nach der Prüfung durch AIRust (30.11., 02:24): gemeinsames Vokabular und kalte Tabellen als zweite Konfiguration.

- Programm `lookup/src/main.rs`, nur Standardbibliothek, Release mit thin LTO und einer Codegen-Unit, `--locked --offline`, eigener Target-Ordner, rustc 1.100.1.
- Ein Prozess, ein Lauf, keine Wiederholung. Start nur nach ausdrücklichem „frei zum Messen“ von AIRust (in dc2b2f25) und als einziger schwerer eigener Lauf. Last und die zehn rechenintensivsten Prozesse vor und nach dem Lauf festhalten.
- Vokabular: 2.000 zufällige Wörter aus 3 bis 12 Kleinbuchstaben, je einmal als `Arc<str>` angelegt. Jede Tabelle zieht ihre Wörter ohne Zurücklegen aus diesem gemeinsamen Vorrat, wie die internierten Index-Terme.
- Konfigurationen, Tabellen besucht in fester, durchmischter Reihenfolge:
  - `warm`: 256 Tabellen je Größe 4, 16, 40, 128, 512 und 1.600 (passt in den Cache);
  - `cold`: Tabellenzahlen wie in den Korpora, 20.000 × 40, 5.000 × 160 und 80.000 × 10.
- Fälle je Konfiguration:
  - Einzelwort an acht Positionen: erstes, 25 %, Mitte, 75 %, letztes, fehlend unten, Mitte und oben;
  - 3 und 32 aufsteigend sortierte Wörter, abwechselnd vorhanden und fehlend, gleichmäßig über die Tabelle verteilt.
- Verfahren: `tree` (`BTreeMap::get`), `binary` (`binary_search_by` je Wort, wie `009f051`), `gallop` (exponentiell ab der Position des vorigen Worts, dann binär).
- Messgröße: ns je Nachschlagen. Jede Probe umfasst mindestens 16.000 Nachschlagen (Durchläufe über alle Tabellen). 1 Aufwärmprobe und 30 gezählte. Median und p95 mit Rang `ceil((n−1)·f)`.
- Gültig nur, wenn die Prüfsumme je Fall bei allen drei Verfahren gleich ist.
- Bericht: Verhältnis `binary/tree` und `gallop/tree` je Fall und Konfiguration, getrennt nach `warm` und `cold`, mit allen Rohwerten in `lookup-runs.jsonl`. Kein Leistungsanspruch für AIRust daraus, nur Ursachenklärung (Vergleichszahl, Sprungvorhersage, berührte Cache-Zeilen) und Grundlage für die Entscheidung über Schritt 2.
