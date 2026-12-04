# FUZZRATE2

Basis ead6d65, Kandidat 202e4180fd595b204cb38da301147f6ebb7f5d3e.
Der bisherige Cachezweig verwendete das Ende der Eingabe als Selektor null. Jetzt veröffentlichen die vier Selektoren 21, 60, 9f und de (hex) den variablen Index über eine vorbereitete ungültige Datei. Die übrigen regulären Eingaben laden einen nicht leeren Referenzcache. Dessen einzige dauerhafte Initialisierung je Prozess ist von OnceLock geschützt. Die Kopien und Beschädigungen benutzen std::fs::write ohne Synchronisation. Der Textsuchmodus mit Präfix ? bleibt eigenständig.

Für die Position wird weiter 64 + salt % Nutzlänge verwendet, für die Art salt % 3. Ein vorhandenes Salt bleibt erhalten. Bei Eingabeende dient das letzte echte Byte als Salt, bei ganz leerer Eingabe null. Der Referenzcache enthält mindestens 256 Nutzbytes. Der nachfolgende JSON-Decoder bekommt wie zuvor denselben Teil der Eingabe.

Die statische Auswertung prüft alle 973 Manifest-Hashes. Anzahl der Seeds je Zweig und Anzahl der unterschiedlichen Saltwerte (letztere sind Positionsselektoren, keine dynamisch gemessenen Byteadressen):

```
Frozen manifest
inputs 973 end-of-input at selector 645
path checksum/rehashed/magic; distinct position selectors by branch
old-save [729, 50, 23] [22, 26, 17]
new-save [5, 0, 0] [1, 0, 0]
new-reference [294, 320, 354] [52, 56, 47]
Four explicit regression seeds
inputs 4 end-of-input at selector 1
path checksum/rehashed/magic; distinct position selectors by branch
old-save [2, 1, 1] [1, 1, 1]
new-save [1, 1, 1] [1, 1, 1]
new-reference [0, 1, 0] [0, 1, 0]
```

Die vier zusätzlichen Eingaben stehen im nativen Seed-Test. Ausgeführt wurden der Replay aller eingefrorenen Seeds, der Textsuchtest und der neue Test für Ersetzen und Beschädigen. Nach einer Neuberechnung der Prüfsumme sind wie bisher sowohl Annahme mit verwendbarem Index als auch Ablehnung mit erhaltenen Originalen zulässig. Die statische Zählung unterscheidet diese beiden Resultate nicht.

Rotprobe in eigener Quellkopie: save meldet Erfolg bei vorhandenem Ziel und lässt dessen Bytes stehen. Der frühere Testrahmen besteht mit denselben vier neuen Eingaben. Der neue scheitert beim Laden des ausgewählten ersten Seeds an der ungültigen Zieldatei. Nach Rücknahme ist der Quelldiff leer und der Test grün.

Kandidaten-Quick 20261204T091827Z-7e8d2268 auf 202e4180fd595b204cb38da301147f6ebb7f5d3e. Der enthaltene fuzz-lexical/short führte 2294 Eingaben aus und hinterließ kein Fundartefakt. Keine Durchsatzmessung.
executed: fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, fuzz-lexical/short
reused: contracts/default, controller/default, pdf-backend/default
skipped: 
