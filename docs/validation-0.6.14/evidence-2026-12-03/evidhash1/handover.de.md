# EVIDHASH1

Basis d4dcd2d, Kandidat 5207c45 auf opt/EVIDHASH1. Die vor dem ersten Lauf gespeicherte Aufnahmeregel steht in REGEL.md. Schon eine steigende Speicherkennzahl schließt die Aufnahme aus.

Jeder Arm wurde in einem eigenen Zielordner gebaut. Gezählt wird jeweils nur capture_evidence oder verify_evidence, ohne Aufbau, Inferenz und Ausgabe der Resultate. A2 muss für alle Zähler und Ausgaben mit A übereinstimmen.

In jeder Tabellenzelle stehen Allokationen / angeforderte Bytes / Spitzenheap in Bytes / Faktenhashes / Regelhashes / Kontrollpunkte.

| Fall | API | A | A2 | B |
|---|---|---:|---:|---:|
| empty | capture | 3 / 435 / 435 / 0 / 0 / 3 | 3 / 435 / 435 / 0 / 0 / 3 | 3 / 435 / 435 / 0 / 0 / 3 |
| empty | verify | 3 / 374 / 374 / 0 / 0 / 2 | 3 / 374 / 374 / 0 / 0 / 2 | 3 / 374 / 374 / 0 / 0 / 2 |
| unique | capture | 640 / 85835 / 16696 / 16 / 16 / 35 | 640 / 85835 / 16696 / 16 / 16 / 35 | 656 / 88443 / 20328 / 16 / 16 / 35 |
| unique | verify | 159 / 27198 / 3392 / 16 / 16 / 34 | 159 / 27198 / 3392 / 16 / 16 / 34 | 159 / 28782 / 6960 / 16 / 16 / 34 |
| repeated | capture | 1266 / 166215 / 27035 / 32 / 32 / 51 | 1266 / 166215 / 27035 / 32 / 32 / 51 | 1146 / 137447 / 29243 / 16 / 2 / 51 |
| repeated | verify | 304 / 51454 / 3376 / 32 / 32 / 50 | 304 / 51454 / 3376 / 32 / 32 / 50 | 152 / 20638 / 5078 / 16 / 2 / 50 |
| denied | capture | 12 / 3154 / 2194 / 0 / 1 / 18 | 12 / 3154 / 2194 / 0 / 1 / 18 | 12 / 4210 / 3314 / 0 / 1 / 18 |
| denied | verify | 240 / 22186 / 9468 / 0 / 0 / 50 | 240 / 22186 / 9468 / 0 / 0 / 50 | 240 / 23242 / 10524 / 0 / 0 / 50 |
| stale | capture | 27 / 5010 / 3922 / 1 / 1 / 18 | 27 / 5010 / 3922 / 1 / 1 / 18 | 28 / 6130 / 5106 / 1 / 1 / 18 |
| stale | verify | 312 / 51890 / 3796 / 32 / 32 / 50 | 312 / 51890 / 3796 / 32 / 32 / 50 | 160 / 21074 / 5498 / 16 / 2 / 50 |
| abort | capture | 78 / 12452 / 6694 / 2 / 2 / 20 | 78 / 12452 / 6694 / 2 / 2 / 20 | 76 / 12676 / 7942 / 2 / 1 / 20 |
| abort | verify | 119 / 14648 / 2256 / 2 / 2 / 20 | 119 / 14648 / 2256 / 2 / 2 / 20 | 115 / 14744 / 3216 / 2 / 1 / 20 |

Verglichen wurden Export, Fingerabdruck, Berichtsbytes einschließlich Reihenfolge der Befunde, Fehler und Anzahl der Kontrollpunkte. Der Abbruchfall löst am 20. Kontrollpunkt über den regulären CancellationToken aus. Der verweigerte Verifikationsfall prüft alle 32 Beweise ohne einen Fakten- oder Regelhash. Die Erfassung meldet gemäß Basis den ersten Scope-Fehler nach dem ersten Regelhash.

Der Fall unique enthält 16 Beweise mit je einer eigenen Tatsache und Regel. Der Fall repeated enthält 32 Beweise mit 16 Tatsachen und zwei Regeln. Der Fall stale ändert die erste Tatsache nach der Erfassung.

**Ohne Aufnahme geschlossen.** Folgende Kennzahlen verletzen die Regel.

| Fall | API | Kennzahl | Basis | Kandidat |
|---|---|---|---:|---:|
| unique | capture | Allokationen | 640 | 656 |
| unique | capture | angeforderte Bytes | 85835 | 88443 |
| unique | capture | Spitzenheap | 16696 | 20328 |
| unique | verify | angeforderte Bytes | 27198 | 28782 |
| unique | verify | Spitzenheap | 3392 | 6960 |
| repeated | capture | Spitzenheap | 27035 | 29243 |
| repeated | verify | Spitzenheap | 3376 | 5078 |
| denied | capture | angeforderte Bytes | 3154 | 4210 |
| denied | capture | Spitzenheap | 2194 | 3314 |
| denied | verify | angeforderte Bytes | 22186 | 23242 |
| denied | verify | Spitzenheap | 9468 | 10524 |
| stale | capture | Allokationen | 27 | 28 |
| stale | capture | angeforderte Bytes | 5010 | 6130 |
| stale | capture | Spitzenheap | 3922 | 5106 |
| stale | verify | Spitzenheap | 3796 | 5498 |
| abort | capture | angeforderte Bytes | 12452 | 12676 |
| abort | capture | Spitzenheap | 6694 | 7942 |
| abort | verify | angeforderte Bytes | 14648 | 14744 |
| abort | verify | Spitzenheap | 2256 | 3216 |

Die vorhandenen Baumknoten speichern im Kandidaten je Fakten- und Regeleintrag zusätzlich einen optionalen String. Ein einmal berechneter Hash bleibt bis zum Ende des Aufrufs im Index. Beim Erfassen benötigt der exportierbare Beleg außerdem eine eigene Kopie des Faktenhashs. Das betrifft auch IDs, die nur einmal vorkommen. Wegen der verletzten Aufnahmeregel endet die Prüfung nach der vollständigen Zählserie.
