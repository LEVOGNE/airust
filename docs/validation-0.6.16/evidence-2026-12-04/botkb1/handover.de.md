# BOTKB1

Zweig opt/BOTKB1, Commit d6265eb1492d73396a6841be4d3e0ec47aefe7d1, Basis c1fd6e3f33156cdf4216519a6100883d51a05341.

Der Web-Bot verarbeitet die freigegebenen Zeilen in derselben Reihenfolge. Erst nach erfolgreichem Beanspruchen gehen Eingabe, Ausgabe und optionale URL in das Trainingsexemplar über. Der Test prüft die bereits beanspruchte Zeile, Unicode, Metadaten, Gewicht und Neuöffnung. Der vorhandene Routentest mit Fehler bei der zweiten Einfügung prüft Markierung, gespeicherten Präfix und trainierte Antworten. Gemessen wurde ein Aufruf von store_approved_in_training auf einer In-Memory-SQLite-Datenbank nach dem Laden der Zeile. Die geladene Zeile gehört bei B dem Aufruf.

DHAT je Fall, Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus unabhängigen Archiven der Basis, B aus einem Archiv des Kandidaten, alle mit eigenem Zielordner. Die SQLite-C-Allokationen liegen außerhalb des Rust-Allokators.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| short | 8 / 836 / 836 | 8 / 836 / 836 | 5 / 794 / 794 |
| no_url | 7 / 808 / 808 | 7 / 808 / 808 | 5 / 794 / 794 |
| long | 8 / 22318 / 22318 | 8 / 22318 / 22318 | 5 / 7954 / 7954 |
| claimed | 6 / 700 / 700 | 6 / 700 / 700 | 0 / 0 / 0 |
| error | 10 / 886 / 886 | 10 / 886 / 886 | 7 / 844 / 844 |

Rotprobe (falsche Prüfung der Anzahl beanspruchter Zeilen) im eigenen Target: stale_approval_and_restart_preserve_a_single_complete_example rot. Nach Rücknahme kein Quelldiff, Einzeltest grün. Übergabevergleich der Ausgaben je Zählfall bytegleich. Keine Zeitmessung. Die geänderten Web-Tests liegen außerhalb der Miri-Gruppen.

Quick 20261204T123504Z-268c96a0 auf dem Kandidaten bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1083 bestanden, 3 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
