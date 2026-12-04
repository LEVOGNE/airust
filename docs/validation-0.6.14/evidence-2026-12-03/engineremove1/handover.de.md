# ENGINEREMOVE1

Basis d4dcd2d, Kandidat 83521cb.

Je Fall enthalten A, A2 und B die Allokationen, angeforderten Bytes, maximal gleichzeitig lebenden Bytes und kopierten Termschlüssel während des Eingriffs. Der Bestand hat 257 verschiedene Terme im betroffenen Dokument. Jeder Arm wurde separat aus einem Git-Archiv gebaut.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| plain-exclusive-remove | 1 / 180 / 180 / 0 | 1 / 180 / 180 / 0 | 1 / 180 / 180 / 0 |
| plain-exclusive-replace | 11 / 1129 / 1023 / 0 | 11 / 1129 / 1023 / 0 | 11 / 1129 / 1023 / 0 |
| plain-missing | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| plain-sister-remove | 1 / 180 / 180 / 0 | 1 / 180 / 180 / 0 | 1 / 180 / 180 / 0 |
| plain-sister-replace | 11 / 1129 / 1023 / 0 | 11 / 1129 / 1023 / 0 | 11 / 1129 / 1023 / 0 |
| shared-exclusive-remove | 1 / 116 / 116 / 0 | 1 / 116 / 116 / 0 | 1 / 116 / 116 / 0 |
| shared-exclusive-replace | 14 / 1297 / 1191 / 0 | 14 / 1297 / 1191 / 0 | 14 / 1297 / 1191 / 0 |
| shared-missing | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| shared-sister-remove | 544 / 91821 / 9901 / 257 | 544 / 91821 / 9901 / 257 | 519 / 84533 / 2381 / 0 |
| shared-sister-replace | 557 / 93002 / 10248 / 257 | 557 / 93002 / 10248 / 257 | 532 / 85714 / 3456 / 0 |

Die Rückgaben, die JSON-Exporte beider Indizes und die Rangfolgen einschließlich Score-Bits stimmen in allen zehn Fällen zwischen den drei Armen überein. Nach dem Löschen im Original wird der Schwesterklon separat ersetzt. Der Regressionstest vergleicht auch die internen Gruppen und Postings mit unabhängigen Neuaufbauten, da der öffentliche Export nur Einträge enthält.

Der neue Einzeltest besteht auf d4dcd2d ohne Features und mit shared-index. Die Fehlervariante entfernt eine Gruppe, sobald sie nur noch ein Mitglied hat. Der Test scheitert am direkten Gruppenvergleich. Nach Rücknahme ist der Diff leer und der Test grün.

Quick --candidate 20261204T042818Z-8e78085c auf 83521cb ist grün. Acht Bereiche ausgeführt, drei passende Belege übernommen (contracts, controller, pdf-backend). Die beiden Clippy-Konfigurationen bestanden. Nativ bestanden 276 Tests mit Standardfeatures und 1.066 mit allen Features, drei weitere Tests waren mit allen Features als ignoriert markiert. Concurrency/short bestand mit 104 Tests und zwei weiteren ignorierten Tests. Der lexikalische Fuzz-Kurzlauf führte 974 Einheiten aus, darunter den Startkorpus mit 973 Dateien. Beide ausgelösten Fuzz-Kurzläufe endeten ohne Artefakt.
Miri-Gruppe index separat mit shared-index und execution geprüft. 42 Tests bestanden, einschließlich des neuen Regressionstests. Gruppenlaufzeit einschließlich Build 1.121,5 Sekunden. Die vier planmäßigen nativen Index-Kontrollen wurden im Interpreter ausgelassen. Die übrigen Miri-Gruppen waren nicht Teil dieses Zweiglaufs.
