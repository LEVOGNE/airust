# PDFPEAK1

Der Zweig `opt/PDFPEAK1` enthält den Test-Commit `09352d752b50d5f6bc5da62e7429193d98bfd758` auf `ee7db71`. Der korrigierte Stand gibt den Parser vor dem Aufbau der Trainingsbeispiele frei. Auf 16 Seiten mit vielen Chunks sinkt der Spitzenheap um 730.675 B auf das Niveau der Basis.

## DHAT

| PDF und Konvertierung | f95a6c0 (Basis) | 896c928 (Rückschritt) | ee7db71 (Korrektur) |
| --- | ---: | ---: | ---: |
| 16 Seiten, Trainingsbeispiele | 4.961.373 B | 5.692.048 B | 4.961.373 B |
| 16 Seiten, Vorschau und Wissensbasis | 4.961.373 B | 5.692.048 B | 4.961.373 B |
| 3 Seiten, Trainingsbeispiele | 481.799 B | 481.799 B | 481.799 B |
| 3 Seiten, Vorschau und Wissensbasis | 481.799 B | 500.201 B | 500.201 B |

DHAT 0.3.3 zählt die gleichzeitig lebenden angeforderten Heapbytes des gesamten jeweiligen Aufrufs. Pro Zelle zwei getrennte frische Prozesse, im zweiten Durchgang umgekehrte Reihenfolge der drei Stände. Das Profil beginnt unmittelbar vor dem Aufruf und endet, während dessen Rückgabewert lebt. Ausgabevergleich und Dateischreiben folgen danach. Spitzenheap, Heap bei Rückkehr, insgesamt angeforderte Bytes und Ergebnisangaben stimmen in beiden Durchgängen überein. Die 24 Einzelbelege stehen in `counts/`, die Zusammenfassung in `result.json`. `verify.py` vergleicht auch die vollständigen serialisierten Trainingsbeispiele. Alle zwölf Ausgaben je Eingabe sind bytegleich.

Für `pdf_to_training_examples` laufen auf allen drei Ständen dieselben öffentlichen Aufrufe. Die kombinierte Methode kam erst nach `f95a6c0`. Als Basis für die Vorschau dienen deshalb die beiden öffentlichen Bibliotheksaufrufe der damaligen ausführlichen CLI aus `src/bin/pdf2kb.rs` ab Zeile 237. Die Rohvorschau von drei Seiten wird freigegeben, dann folgt `pdf_to_knowledge_base`. Auf den beiden neueren Ständen läuft `pdf_to_knowledge_base_with_preview` mit einem Callback, der die Seiten unmittelbar konsumiert. Auf allen Ständen gilt `PdfImportLimits::default()`. Terminalformatierung und Ausgabe gehören nicht zur Zählung.

Für den Drei-Seiten-Kontrollfall wurde `tests/fixtures/pdf/count-subtrees-correct.pdf` direkt übernommen. Die Chunkgröße entspricht der Voreinstellung, die Mindestgröße ist eins. Es entstehen drei Beispiele. Beim kombinierten Vorschauweg liegt das Maximum sowohl vor als auch nach der Korrektur um 18.402 B über der alten CLI-Basis. Das Prozessmaximum dieses kleinen Falls liefert keinen Nachweis für die Lebensdauer bei der Beispielerzeugung.

Der zweite Fall nutzt den PDF-Generator aus `tests/support/pdf_fixture.rs`, 16 Seiten mit jeweils fünf kurzen Textzeilen und viele überlappende Chunks (maximal acht Zeichen, Überlappung sieben, Mindestgröße eins, Absatz- und Satzteilung aus). Er liefert 5.347 Beispiele. Hier erreicht die Korrektur die Basisspitze auf das Byte genau. Die Differenz von 730.675 B gilt für diesen Bestand und diese Konfiguration. Beide PDFs und die Quelle für den generierten Bestand liegen in `inputs/`.

## Regression und Reproduktion

Der native Test hält eine schwache Referenz auf den tatsächlichen Parser. Während der Vorschau prüft er einen starken Besitzer, während der Materialisierung der Beispiele auf jeder der drei Seiten null. Die Tests prüfen zusätzlich, dass sie ein geöffnetes Dokument, alle drei Seiten und drei Ausgabebeispiele gesehen haben. Der Produktionsbau verwendet für den privaten Typnamen direkt `pdf_oxide::PdfDocument`. Die DHAT-Programme rufen die Originalstände ohne Testinstrumentierung auf.

- `f95a6c0` besteht den Test des schon vorhandenen Trainingswegs.
- Auf dem tatsächlichen Rückschritt `896c928` scheitern beide Tests am ersten Aufbau der Beispiele mit einem starken Besitzer statt null.
- Auf der Korrektur bestehen beide. Die drei Patches und Testprotokolle liegen hier. Der PDF-Lader gehört laut `scripts/run_miri.py` zu keiner Miri-Gruppe.

Zum Nachzählen im Tower-Bauumfeld dient `bash nachzaehlen.sh <AIRust-Repository>`. Das Skript legt neue Git-Archive und Cargo-Zielordner unter `TMPDIR` an. Das Programm und seine identische Auflösung über alle Stände stehen in `probe/`. Gezählt wurde auf Linux x86_64 mit rustc 1.100.1, Cargo im Dev-Profil, Debug-Informationen und inkrementeller Build aus. Weder der Zähler noch seine Abhängigkeiten gelangen in das AIRust-Paket.

Der Kandidatenlauf `20261203T085423Z-a115e183` auf `09352d7` bestand in seinem eigenen Cargo-Zielordner. Alle acht Quick-Bereiche wurden ausgeführt, darunter beide Clippy-Konfigurationen. Die Standard- und All-Feature-Suiten weisen die planmäßig ignorierten Einzeltests im Protokoll aus. Ergebnis und Bereichsübersicht stehen in `quick-result.json` und `quick.log`.
