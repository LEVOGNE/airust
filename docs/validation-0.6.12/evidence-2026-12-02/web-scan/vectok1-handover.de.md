# VECTOK1

Zweig opt/VECTOK1, 00ebbaf3e232b8e98cfe8c938e5a798eaf8301b6 auf 3c56989. Die Speicherfunktion sammelt für jeden Bestandstext die eindeutigen Terme und zählt für den neuen Text die Vorkommen einmal. Die sortierten Schlüssel der Dokumentfrequenzen bestimmen weiterhin die Reihenfolge im dichten gespeicherten Vektor. Vorhandenes embedding_json wird nicht gelesen.

Die zehn über die Einfügeroute gespeicherten embedding_json-Felder sind zwischen Basis und Kandidat bytegleich. Die Fälle enthalten leeren Text, Satzzeichen, Wiederholungen, Unicode, Duplikate und wachsendes Vokabular. Der Routentest liest aus SQLite und verwendet die bisherigen Rechenfunktionen als Referenz. Die vorhandene Prüfung der Projektion (leeres embedding_json und created_at, gleiche Inhalte) bleibt bestehen. Für die Zählung wurde nur in Laborkopien und nur unter cfg(test) der Tokenizer-Einstieg gezählt, direkt um den ersten Einfügeaufruf. Bei n vorhandenen Zeilen liefert die Basis 2n+3, der Kandidat n+1 Aufrufe (n=0 bis 9). Die einmalige Tokenisierung scheitert auf der Basis bereits beim ersten Einfügen. Siehe result.json, basis.log, kandidat.log und einmal-basis.log.

Eine getrennt übersetzte Fehlervariante addiert die Termhäufigkeit statt eins zur Dokumentfrequenz des neuen Texts. Der Vergleich mit den gespeicherten Bytes schlägt beim Text mit wiederholtem „Straße“ (Eintrag 3) fehl.


Der Vorlauf mit gemeinsamem Cargo-Zielordner ist als Basis der Übergabe verworfen.

Kandidatenlauf 20261202T213936Z-d35849bf auf dem angegebenen Commit.

```text
EXECUTED  fmt/default                      passed           0.7s (quick suite)
EXECUTED  clippy-default/default           passed           6.5s (quick suite)
EXECUTED  clippy-all/default               passed          25.8s (quick suite)
EXECUTED  test-default/default             passed          48.5s tests={'passed': 271, 'failed': 0, 'ignored': 0} (quick suite)
EXECUTED  test-all/default                 passed         312.5s tests={'passed': 1015, 'failed': 0, 'ignored': 3} (quick suite)
EXECUTED  contracts/default                passed           0.7s (quick suite)
EXECUTED  controller/default               passed          12.9s (quick suite)
EXECUTED  pdf-backend/default              passed          28.6s tests={'passed': 14, 'failed': 0, 'ignored': 0} (quick suite)
RESULT    passed
```
