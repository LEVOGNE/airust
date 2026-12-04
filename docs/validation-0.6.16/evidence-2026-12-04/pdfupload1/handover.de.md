# PDFUPLOAD1

Zweig opt/PDFUPLOAD1, Commit `9fcf84f066b4dc2f7f318fd96c2c36eb20fac373`, Basis `8803fe3a1e9117061092b0f419f3d9713956ec86`.

Gezählt wird die Übergabe nach der PDF-Konvertierung bis zur Veröffentlichung im RAM, vor dem Training. Unter DHAT laufen der Metadatenwechsel, die Stapelbildung und der Schreibweg in SQLite. Die Anfangsgrenze liegt auf der Basis vor der ersten Beispielkopie und auf dem Kandidaten vor dem Ändern der Metadaten. Die Nutzbytes zählen die UTF-8-Länge von Eingabe, Antwort und JSON-Schlüsseln/-Stringwerten je tief kopiertem Beispiel. Standard ist sentences.pdf. Der zweite Fall nutzt data/pdf/sample.pdf und einen 229 Byte langen übergebenen Dateinamen. Die erste Transaktion wird per Trigger abgewiesen, die zweite veröffentlicht. Die Datenbank wird erneut geöffnet und der importierte Bestand verglichen. Rotprobe mit falschem Quelldateinamen.

Werte je Arm: Anzahl der tiefen Beispielkopien, kopierte Stringbytes, Allokationen, angeforderte Bytes und zusätzlicher Spitzenheap in Bytes.

| Fall | A | A2 | B |
| --- | --- | --- | --- |
| mehrseitig-lang 1 | 12 23312 124 40422 32972 | 12 23312 124 40422 32972 | 0 0 26 9102 2912 |
| standard 1 | 6 894 60 5920 5508 | 6 894 60 5920 5508 | 0 0 10 1002 638 |

Die .out-Dateien enthalten die Antworten bzw. Daten und Zustände. A, A2 und B wurden aus eigenen Quellkopien in getrennte Zielordner gebaut. Die Zählung liefert keine Laufzeitmessung.

Quick `20261204T112323Z-9db47b28` bestanden. Eigener Zielordner im jeweiligen Worktree.

Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1075 bestanden, 3 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
Lücken im Quick: keine.
Die Web-Tests gehören zu keiner Gruppe in scripts/run_miri.py.
