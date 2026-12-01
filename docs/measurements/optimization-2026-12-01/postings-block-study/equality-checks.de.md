# UPSERT1 Schritt 2 · Laborübergabe

Die Mikrostudie auf `66b1dea90e790fd60a5a4dd83d050f6090e52d70` ist für die Regelprüfung vorbereitet. A ist ein vollständiges Quellarchiv. B unterscheidet sich in der privaten Postingliste, ihrer Einbindung und dem Term-Cursor. Der Patch liegt als `implementation.diff` im Labor. Die Originaldaten der Vorstudie `a1742e34` sind erhalten.

## Korpuskontrolle ohne Zeitnahme

Gezählt wurden neue Allokationen innerhalb des Einfügens in schon bestehende Listen für die sechs häufigsten Terme. Pro Term und Dokument wird gezählt, ob sich die gesamte Anzahl angeforderter Allokationsblöcke erhöht. Eine Zunahme kann mehrere Allokationen enthalten. Äußere HashMap-Zugriffe und neue Listen fallen außerhalb dieser Ereignisdefinition.

| Strom | Dokumente | Terme | Postings | Dokumente mit gleichzeitigem Wachstum in 0 / 1 / 2 / 3 / 4 / 5 / 6 der sechs Listen, Basis |
|---|---:|---:|---:|---|
| memory_benchmark | 100.000 | 100.006 | 898.863 | 85.715 / 0 / 0 / 0 / 0 / 0 / 14.285 |
| AIRust-Referenztext | 1.143 | 4.159 | 44.727 | 786 / 273 / 77 / 7 / 0 / 0 / 0 |

Die sechs häufigsten natürlichen Listen haben 804, 644, 530, 409, 401 und 400 IDs. Alle sechs Terme kommen in 88 Abschnitten gemeinsam vor. Die UTF-8-Bytes aller 1.143 Abschnitte stimmen mit den dokumentierten Spannen in den 41 Quelldokumenten überein.

In der Blockform wurden beim natürlichen Aufbau 119 Listen umgestellt, 92 neue Endseiten angehängt und 89 volle Seiten beim Einfügen in der Mitte geteilt. Auf ihren 419 Seiten liegen 16.554 Einträge bei 26.816 verfügbaren Plätzen. Im synthetischen Strom gab es 103 Umstellungen, 12.368 neue Endseiten und null mittige Teilungen. Diese Zahlen beschreiben die Geometrie. Der Bytevergleich einschließlich BTreeMap-Knoten, äußerer Tabelle und gegebenenfalls Arc-Allokationen ist als eigene DHAT-Zählung in der Regel vorgesehen.

## Gleichheit vor dem Einfrieren

- 3.792 eingefrorene BM25-/TF-IDF-Fälle zur Basis und zur Linux-Referenz bytegleich in A und B, jeweils direkt und mit `shared-index`. SHA-256 `bf2800752e1cd4fa175e1ac6e36b79d8130758eeb6765c996581f198fb282805`. Der Zusatztest prüft auch Treffer-Metadaten. Nach JSON- und Cache-Laden werden die Score-Bits erneut verglichen.
- Je Arm und Speicherform 18 bytegleiche Artefakte aus Einfügen, Ersetzen (darunter unveränderter Text), Löschen und Lade-Rundreise. Dazu zählen Index-JSON, Cache und neu geschriebener Cache, Trefferlisten sowie Memory- und Versionssnapshot. Eine mutierte Kopie lässt beim Original Treffer und JSON bytegleich.
- Je Arm 44 Index-Modultests direkt und 46 mit geteilter Form. Darunter sind exakte Frequenz, Sprung ab 32 übersprungenen IDs und Abbruch am Checkpoint. Der erste Filter `index::tests` hatte null Tests ausgewählt. Die genannten Zahlen stammen aus dem korrigierten Lauf `index::`. Das hier war eine Laborprüfung.
- Auf beiden Korpora stimmen die unabhängigen Prüfsummen für Aufbau, umgekehrte und gemischte Einfügungen, Änderungen an der Blockgrenze, Löschen, Sprung- und Suchfälle überein. Alle drei Korpora der archivierten Lese-/Änderungskontrolle liefern auch mit der Blockform exakt die früheren Orakel.
- Alle drei absichtlich falschen Varianten kompilierten. Ein beim Teilen verlorener Eintrag verletzte die Listeninvariante. Das Überspringen der ersten ID beim Seitenwechsel ergab eine andere Prüfsumme. Eine nach Löschung stehengebliebene Untergrenze wurde durch die Prüfung beim Löschen des ersten Schlüssels erkannt. Vollständige Ausgaben stehen in `variants/{split,cursor,lower}/`.

`evidence/green.json` enthält den maschinell geprüften Gleichheitsbeleg. `evidence/count-*.json` enthält die Allokationsereignisse. `MESSREGEL.md` nennt die Entscheidungsgrößen und Grenzen. Die Aufbaustrom- und Grenzfallproben haben bislang nur den uhrlosen Modus durchlaufen. Aufbauzeit, Latenz, Live-Heap in Bytes und Aufnahmeentscheidung stehen aus.

