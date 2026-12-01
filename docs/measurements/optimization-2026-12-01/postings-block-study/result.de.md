# UPSERT1 Schritt 2 · Blockform geschlossen

AIRust hat die Blockform am 1. Dezember 2026 geschlossen. Es gibt keinen Produktzweig und keine Wiederholung. Die 159 Prozesse der Regel `60b3a5e1…` liefen einmalig von 19:36:01 bis 19:49:22 Uhr (Berlin) auf Basis `66b1dea`. Das formale Urteil lautet „nicht entscheidbar“. Fünf Kontrollkennzahlen bei Fehlsuche, Listenende und erster Klonänderung lagen außerhalb des Bands. A2/A reichte dort von 0,833 bis 1,125, die Zeiten lagen jeweils unter einer Mikrosekunde.

| Korpus | Aufbau B/A direkt | Aufbau B/A geteilt | Live-Heap B/A direkt | Live-Heap B/A geteilt |
|---|---:|---:|---:|---:|
| 100.000 synthetische Dokumente | 0,382 | 0,422 | 0,755 | 0,760 |
| 1.143 natürliche Textabschnitte | 0,872 | 0,893 | 0,994 | 0,982 |

Die Aufbauwerte sind Mediane über sieben Prozesse je Arm. Die Heapwerte stammen aus der separaten DHAT-Zählung. Beim synthetischen Aufbau konnte B an volle Listen jeweils eine neue Endseite anhängen. Es gab 12.368 solche Seiten und keine mittige Teilung. Der natürliche Termstrom benötigte auch 89 mittige Teilungen. Das monotone Anhängen erklärt den Aufbauvorteil der Blockform. Einen isolierten Zeitanteil für diesen Mechanismus hat die Studie nicht erhoben.

101 entscheidende Kostenkennzahlen überschritten B/A ×1,10. Auf dem natürlichen Korpus mit geteiltem Index betrug der Median beim Häufigkeitsersatz ×4,42, das p95 beim Einfügen in die Mitte eines vollen Blocks ×3,20. Umgekehrtes Einfügen kostete beim direkten synthetischen Index im Median ×3,00. In der Archivkontrolle `base` lag kombiniertes Einfügen und Entfernen im Median bei ×1,25. Auch das Positionieren und Durchlaufen kurzer Listen verteuerte sich: bei einem Eintrag auf ×1,27, bei zehn auf ×1,37. Der Lesepfad ist für jede Suche relevant. Damit trägt der Aufbauvorteil die Übernahme fachlich nicht.

Ein späterer Entwurf müsste gezielt das Anhängen beschleunigen und die Kosten für Lesen, Ersetzen und mittige Änderungen bewahren. Daraus folgt derzeit kein Arbeitsauftrag.

Die vollständigen Einzelwerte einschließlich aller langsameren Fälle und Kontrollverletzungen stehen in [summary.json](summary.json), die Prozessprotokolle mit Last und Verweisen auf die Rohproben in [runs.jsonl](runs.jsonl). Die SHA-256-Summen beginnen mit `149b1ce3` beziehungsweise `d5a5d5f5`.
