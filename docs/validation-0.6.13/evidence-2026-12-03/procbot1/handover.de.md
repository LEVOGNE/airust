# PROCBOT1

Der lokale Zweig opt/PROCBOT1 enthält 9a1260fc7f5278d96ba85bdc2a981e294770d14f auf 19eca5cb13893253a89a336459fa2e7c9d5ebec0. Der Prozessor erfasst die höchste Roh-ID, liest absteigend bis zu 256 Pending-Einträge auf einmal und prüft weitere Seiten vor der ersten Statusänderung auf Dekodierfehler. Eine neue ID oberhalb der Startgrenze kommt erst beim nächsten Aufruf dran. Die Grenze friert die ID-Obergrenze ein. Statusänderungen an Bestandszeilen durch andere Aufrufer zwischen zwei Seiten sind dadurch möglich. Der Test für gleichzeitigen Eingang deckt neue IDs ab.

## Deterministische Zählung

SQLite commit_hook zählt erfolgreiche Commits. Die Quellzeile hat jeweils einen zusätzlichen Status-Commit, der in der Spalte für Paare abgezogen ist. Bei einem vorhandenen Hash beendet der Kandidat die Transaktion vor einem Schreib-Commit.

| Ein Quelltext mit 64 Paaren | Basis A und A2 | Kandidat B |
|---|---:|---:|
| 64 verschiedene Paare, Paar-Commits | 128 | 64 |
| 1 neues Paar und 63 Duplikate, Paar-Commits | 2 | 1 |

Bei 2.048 Pending-Zeilen mit je 2.048 Nutzbytes lag das DHAT-Fenster nach dem Befüllen der Datenbank bis zum erzwungenen Fehler bei der ersten Statusänderung. Je Arm ein frischer Prozess. Die Zählung erfasst Rust-Allokationen. Die interne SQLite-Speicherverwaltung liegt außerhalb dieser Zählung.

| Beim Start | A | A2 | B |
|---|---:|---:|---:|
| Spitzenheap in Byte | 4.582.390 | 4.582.390 | 575.006 |
| Angeforderte Byte, kumuliert | 4.909.460 | 4.909.460 | 4.336.020 |
| Allokationen | 8.205 | 8.205 | 8.202 |
| SELECTs bis zum ersten Update | 1 | 1 | 10 |
| SELECTs bei vollständiger Verarbeitung desselben Bestands ohne abgeleitete Paare | 1 | 1 | 18 |

Die Vorprüfung kostet einen zusätzlichen Leseweg über die Folgeseiten. Dadurch bleibt die frühere Fehlerreihenfolge erhalten. Eine unlesbare Zeile auf der letzten Seite lässt sämtliche Statuswerte auf pending.

## Regression und Fehlervertrag

Beim erzwungenen Fehler im zweiten Approved-Insert bleibt die Quelle approved. Das erste Paar bleibt mit Rohzeile 2 (pending) und Approved-Zeile 1 gespeichert. Das zweite Paar hinterlässt keine Zeile. Nach Neustart ist Rohzeile 2 approved. Die Quelle wird wie bisher nicht automatisch wiederholt. Die Basis sowie die separat übersetzte Fehlervariante mit getrennten Inserts lassen zusätzlich Rohzeile 3 zurück und verfehlen die neue Zusicherung. Die zwei Tests für spätere Eingänge und die Dekodierfehlerreihenfolge bestehen auch auf der Basis. Im Test über die Seitengrenze bleiben Rangfolge, abgeleitete IDs und Duplikatverhalten erhalten. Der von einem SQLite-Trigger während der Verarbeitung erzeugte Eingang wird beim zweiten Aufruf verarbeitet.

quick --candidate 20261203T023336Z-f10d0417 lief im zweigeigenen Zielordner. fmt, beide Clippy-Konfigurationen und beide Testsuiten wurden ausgeführt (273 bzw. 1.025 bestanden). Verträge, Controller und PDF-Backend wurden vom Vorlauf übernommen. Keine übersprungenen Bereiche und keine Lücken. Drei im All-Features-Testsatz als ignored markierte Einzeltests. Der Vorlauf deckte den ungeeigneten SQLite-Parametertyp für die Seitenlänge auf. Die endgültige Fassung bindet 256 als u16.

count/ enthält die Zählprogramme, Labor-Quelldifferenz, Grunddaten und Ausgaben für A/A2/B. Keine Zeitmessung.
