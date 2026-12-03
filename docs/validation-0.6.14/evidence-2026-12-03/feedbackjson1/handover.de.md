# FEEDBACKJSON1 auf dem 0.6.14-Stapel

Der Vergleich gilt für Basis `41523d5c95b5fe225a3b3c4f325e26851ed54b47` (A und A2) und Kandidat `2b377d7839f6b79ec2184a0fe2b1e1ea708fada6` (B). Der Kandidat setzt unmittelbar auf dem aufgenommenen FRESHEXPORT1 auf. Er serialisiert die Werte der geordneten Ereignismenge direkt über eine geliehene Serde-Sequenz. In der Basis wurde das Byte-Limit erst am fertigen String geprüft. Im Kandidaten bricht der vorhandene BoundedWriter beim ersten Schreiben über das Limit ab.

## DHAT je Aufruf von FeedbackLedger::to_json

Die drei Zahlen je Zelle sind Allokationen, insgesamt angeforderte Bytes und gleichzeitig lebende Bytes am Spitzenpunkt. Die Ereignisse, das Ledger und die Referenzbytes entstehen vor der Zählung. Der zurückgegebene String lebt beim Auslesen des Spitzenwerts noch. Die drei Programme stammen aus separaten Quellarchiven. `zaehlung.sh` vergleicht alle Rohdateien einschließlich der Zähler zwischen den beiden Basisprogrammen. Zusätzlich vergleicht es jedes Export-, Wiederlade- und Fehlerergebnis zwischen A und B.

| Ereignisse | Ausgabelänge | Byte-Limit | A = A2 | B |
|---:|---:|---:|---:|---:|
| 0 | 45 | 8.388.608 oder 45 | 1 / 128 / 128 | 4 / 120 / 64 |
| 0 | 45 | 44 | 1 / 128 / 128 | 8 / 243 / 187 |
| 1.000 | 226.047 | 8.388.608 oder 226.047 | 4.013 / 774.160 / 512.144 | 16 / 524.280 / 262.144 |
| 1.000 | 226.047 | 226.046 | 4.013 / 774.160 / 512.144 | 20 / 524.403 / 262.267 |

Beim leeren erfolgreichen Export kostet das Wachstum des anfangs leeren Ausgabepuffers drei zusätzliche Allokationen. Beim leeren Export mit zu knappem Limit steigt auch die Spitze um 59 B. Die Anzahl der Allokationen fällt bei 1.000 Ereignissen und exaktem Limit um 3.997, die Spitze um 250.000 B.

## Gleichheit und Rotprobe

Die Ereignisse werden in umgekehrter ID-Reihenfolge eingetragen. Japanische Zeichen, Umlaute, Anführungszeichen und Rückstriche prüfen die UTF-8-Länge und JSON-Maskierung. Die Referenz verwendet einen fest vorgegebenen Umschlag und die Ereignisse in ID-Reihenfolge. Alle drei Arme liefern bei ausreichendem Budget gleiche vollständige Exportbytes. Jedes Ergebnis ist nach erneutem Einlesen und Exportieren wieder bytegleich. Bei einem Byte zu wenig stimmen Fehlervariante und Anzeigetext in allen Armen überein.

| Export | SHA-256 |
|---|---|
| Leer | `cdad3d436ed5c34eb78105e2c2dc750ce47a90604f3b50e03ab6f1e3c9e0ec3c` |
| 1.000 Ereignisse | `1b838ba7f5de6aa224e59a4b7edd9446dbe901912f70b87badc20809a1ac37fd` |

Der neue Regressionstest besteht auf der Basis. Im separaten Mutantenziel erlaubt `to_json` dem Writer genau ein zusätzliches Byte. Die neun bisherigen Feedback-Tests bestehen. Der neue Test scheitert an der erwarteten Variante `FeedbackError::Limit("JSON bytes")`. `rot.patch`, `rot.log` und der leere Rücknahmediff dokumentieren die Gegenprobe.

## Prüfläufe auf 2b377d7

- `quick --candidate` im eigenen Zielordner, Lauf `20261203T214307Z-fca83557`. Alle acht regulären Bereiche ausgeführt und bestanden, darunter Clippy default und all-features. 275 Standardtests, 1.058 Tests mit allen Features sowie 16 Backend-Regressionen bestanden. Drei Tests mit allen Features waren als ignoriert markiert. Kein Testergebnis wiederverwendet.
- Nur Feature `feedback`: alle zehn Integrationstests bestanden, Clippy mit allen Targets und `-D warnings` bestanden.
- Miri-Gruppe `input`: 6/6 in 78,6 s einschließlich Vorbereitung. Der neue Feedback-Integrationstest gehört zu keiner Miri-Gruppe.
- Den ersten Quick-Lauf auf dem inzwischen überholten Zweigstand `95f3c76` habe ich beim Wechsel auf den Stapel mit FRESHEXPORT1 abgebrochen. Der Bericht `vorlauf-fb8e9c1.json` hält ihn als unvollständig fest. Alle oben angegebenen Kandidatenbelege stammen vom neuen Stand. Eine separate Fuzz-Kampagne oder Leistungsmessung fand hier nicht statt.
