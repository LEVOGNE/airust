# PDFLIT1 auf 66f45d1

Der lokale Zweig `opt/PDFLIT1` steht auf `aa1bd643d49b5047bb1508bf86e8981ff5035b1a`. Die Backendversion ist 0.3.5. Die beiden neuen Regressionstests, der vollständige Backend-Regressionstestsatz, der Kandidaten-Quick und der kurze PDF-Fuzzlauf sind grün. Die historische Sammlung stand für den Bytevergleich nicht zur Verfügung.

## Verhalten

Jeder Inhaltsstrom erhält je Parserdurchlauf ein eigenes Budget von `16 × Stromlänge + 65.536`. Ein erfolgloser Scan kann die Grenze überschreiten. Der nächste erfolglose Scan beendet den Strom regulär. Gelesene Operatoren bleiben erhalten. Ein erfolgreich geschlossener Begrenzer verbraucht kein Budget. Ein verschachtelter Aufruf erhält einen eigenen Zähler und stellt beim Verlassen den äußeren wieder her.

Die Änderung erfasst Literal- und Hexstrings im schnellen Parser, in TJ und im Lexer, fehlende Abschlüsse in den rohen Array- und Dictionary-Suchwegen, fehlende Inline-Bildmarken sowie bis zum Stromende gelesene Operandenfolgen. Kommentare verbrauchen ihren Eingabebereich vorwärts. Wo ein zusammengesetzter Suchweg einen Abschluss vermisst, wird die durchlaufene Spanne belastet. Der Zähler belegt die Begrenzung dieser Wiederholungsarbeit. Für Layout, Dekompression oder die gesamte Extraktion leitet sich daraus keine Laufzeitgarantie ab.

## Differenz und Arbeitszähler

Der Bytevergleich am öffentlichen Backend-Einstieg umfasst alle 14 unterschiedlichen Referenz-PDFs im Repository vor der Änderung. In beiden Armen entstanden 17 vergleichbare Seitentexte. Alle waren bytegleich, ebenso Exitcodes und vollständige Fehlerausgaben. Fünf Dateien endeten im gleichen Fehler, darunter eine mit zwei vor dem Fehler extrahierten Seiten. Dateinamen, Seiten und Exitcodes stehen in `vergleich.json`. Zwei zusätzliche gutartige Laborkontrollen ergaben drei weitere bytegleiche Seiten.

Die einzige festgestellte Textabweichung betrifft die aufbewahrte Fuzz-Einheit `literal-recovery.pdf`, erste Seite (Index 0). Der vorhandene Basis-Trace meldet 57 UTF-8-Bytes. Der Kandidat liefert 50 Bytes mit dem bereits gelesenen Text und liefert beim erneuten Abruf dieselben Bytes. Der Originaleintrag trägt SHA-256 `a3fab03157a98248fa53d30cdf448a999c364c00eacb573a1e2bd027bc254bf9`.

| Größe auf der aufbewahrten Einheit | Ergebnis | Herkunft |
|---|---:|---|
| Fehlgeschlagene Literal-Scanschritte, Basis | 47.843.683 je Textdurchlauf | Frühere Modellzählung des Basiswegs, zwei Durchläufe. |
| Belastete Schritte, Kandidat | 348.728 je Textdurchlauf | Direkte Zählung, zwei Durchläufe. Beim zusätzlichen Pfaddurchlauf null. |
| Grenze je durchlaufenem Strom mit 16.384 Bytes | 327.680 | Der auslösende Scan endet regulär und wird mitgezählt. |
| Erster Abruf in einem Release-Bau | 157,42 ms Basis, 1,65 ms Kandidat | Je ein Wert, Basis aus dem vorhandenen Trace. Nur Plausibilitätskontrolle. |

Der Viergrößentest im Backend prüft künstliche Zählerereignisse für 1.000, 2.000, 4.000 und 8.000 Bytes. Die aufsummierten Werte einschließlich des auslösenden Ereignisses betragen 83.000, 100.000, 136.000 und 208.000. Die echte Fuzz-Einheit prüft die Anbindung des Zählers an Parser und Textextraktion. Eine End-zu-End-Reihe aus vier konstruierten PDFs und ein quadratischer Basisvergleich wurden nicht durchgeführt. Der frühere Basiszähler modelliert ausschließlich Literal-Scans, der Kandidatenzähler umfasst weitere Fehlversuche.

Der historische Satz mit 134 fehlerhaften Eingaben sowie die Originale der 14 privaten Handbücher und der Python-Referenz mit 2.488 Seiten waren in den zugänglichen AIRust-Arbeitsordnern nicht vorhanden. Deren veröffentlichte Vergleichswerte aus früheren Versionen sind kein Textvergleich für diesen Commit.

## Prüfläufe

- `quick --candidate` auf dem vollständigen Commit, Lauf `20261203T001917Z-e5df3d8a`, bestanden. Backend 16/16 frisch mit dem Befehl aus dem Validierungsleitfaden. Sieben Bereiche aus `20261203T001034Z-a9c249ae` übernommen, einschließlich beider Clippy-Konfigurationen. Im ersten Lauf hatte der neue Test fälschlich ein zusätzliches Anführungszeichen erwartet. Die Korrektur betraf nur die erwarteten Bytes. Die drei regulär ignorierten Tests der All-Features-Suite sind im Vorlauf ausgewiesen.
- Die Gegenprobe setzt ein neues Budget absichtlich schon beim Eintritt auf beendet. Im getrennten Zielordner neu übersetzt, scheitert der Seitentexttest an der ersten Bytegleichheit. Er liefert null statt 50 Bytes, Exit 101.
- `fuzz-pdf/short`, Lauf `20261203T001919Z-5c4041ba`, Seed 2000868756, 1.519 Ausführungen in 94 s Fuzzzeit. 1.518 Seed-Dateien einschließlich des neuen Falls. Keine Artefakte. Das Budget wurde beim Einlesen des Startkorpus verbraucht. Im Log stehen null neu hinzugefügte Einheiten.
- Herkunftsprüfung bestanden. Alle 381 Originalquellen, sieben gepflegte Quellpfade, der exakte Patch sowie Lizenz- und Hinweistexte sind geprüft. Der historische Fuzz-Seed-Bestand bleibt erhalten, die Backend-Fixtures werden dem PDF-Ziel als weitere Korpusquelle übergeben.

Die Prüfsummen der Belege stehen in `belege.sha256`. Die ursprüngliche Zuordnung der drei Protokolllücken liegt beim Laborbefund `../pdf-slow-66f45d1/ERGEBNIS.md`.
