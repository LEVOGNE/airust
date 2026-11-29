# OPT-06 Vergleich der Suchzeit, Fassung 2 (ersetzt Fassung 1 vor jeder Messung)

Änderung gegenüber `policy-066.md` (Fassung 1, eingefroren 09:52Z, bisher nicht gemessen): Auf Wunsch des Chef-Entwicklers (29.11.2026, 11:0x) kommen Fälle mit langen Dokumenten dazu, weil 12 Wörter je Dokument der günstigste Fall für die dünnbesetzte Rechnung sind. Fassung 1 bleibt unverändert erhalten.

Basis `0d426c7b1c85176d7377c3a30e68d2a012457648`, Kandidat `12be75942e5bea66661fc4e3a34facff07821f09` (opt/OPT-06, eingefroren). Gemessen wird ausschließlich `airust::web::vectordb::similarity_search` über im Speicher erzeugte `VectorEntryRow`-Sammlungen. Laden aus SQLite, Speichern und HTTP liegen außerhalb des Zeitintervalls.

Fälle:
- Je 16, 256 und 4096 Einträge mit je 12 Termen pro Dokument.
- Neu: 256 Einträge mit je 400 Termen pro Dokument.
- Vokabular jeweils fest (32 Begriffe) oder wachsend (zusätzlich ein eindeutiges Wort pro Dokument). Damit 8 Fälle; „256 × 400, festes Vokabular“ ist der erwartete schlechteste Fall für die neue Rechnung.

Reproduzierbare synthetische Texte mit festem Seed, identische Eingaben für beide Stände. Pro Sammlung feste Anfragen mit häufigem, seltenem und fehlendem Term und eine Mischanfrage, `top_k = 5`. Fixtures, Anfragefolge, Treffersignaturen und Messprogramm werden vorab gehasht.

Gleicher Compiler (rustc 1.100.1), Feature `web`, gleiche Abhängigkeitsversionen, Release mit thin LTO und einer Codegen-Unit, getrennte Target-Ordner. Sieben abwechselnde Prozesspaare, Beginn abwechselnd Basis/Kandidat. Gleicher Host, nur nach ausdrücklichem „frei“ für Zeitmessungen aus dem Release-Thread des Chef-Entwicklers. Je Prozess eine ungemessene Aufwärmrunde und fünf gespeicherte Einzelmessungen pro Anfrage. Rohwerte und Last (loadavg und die zehn rechenintensivsten Prozesse vor jedem Prozess) mit Paar, Reihenfolge und Fall behalten. Treffer-IDs, Score-Bits und Reihenfolge in jeder Konfiguration vergleichen.

Auswertung je Fall: p50 und p95 über alle Einzelmessungen je Stand (0-basierter Rang `ceil((n−1)·f)` auf aufsteigend sortierten Werten), dazu das Verhältnis der Prozessmediane je Paar.

Erfolg nur bei:
- identischen Treffern in jedem Prozess und jedem Fall;
- p95-Verhältnis Kandidat/Basis höchstens 1,10 in jedem der 8 Fälle;
- niedrigerem Median im Fall „4096 × 12, wachsendes Vokabular“ in mindestens sechs von sieben Paaren.

Fehler, Abbrüche und jede Regression werden ausgewiesen. Kein Nachmessen nach Ergebnis. Ein Gewinn wird nur für Fälle genannt, deren Median niedriger ist und die in mindestens sechs von sieben Paaren schneller sind.
