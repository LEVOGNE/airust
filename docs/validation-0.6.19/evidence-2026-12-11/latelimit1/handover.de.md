# LATELIMIT1 · Basis cb65e7b

Zwei getrennte Prozessstarts je Zelle lieferten identische Zähler. DHAT 0.3.3 zählt die angeforderten Bytes und den Spitzenheap innerhalb eines Aufrufs. Eingabeaufbau und Dateilesen geschehen davor. Die Werte am Limit reichen bis zur erfolgreichen Rückkehr, die Werte darüber bis zum jeweiligen Fehler. Rohwerte enthalten zusätzlich den Eingabeumfang sowie die Allokationszahl.

- Feedback verwendet 10.000 Ereignisse als Grenze. Evidence verwendet die feste Grenze von 10.000 Belegen. Beide laufen mit 64 MiB JSON-Budget. Die Evidence-Dateien haben eine gültige Prüfsumme über die Daten.
- Memory verwendet ein konfiguriertes Maximum von 1.000 Live-Datensätzen und 64 MiB JSON-Budget. Die Snapshots stammen aus dem öffentlichen Schreib- und Exportpfad, mit Journalgrenze null.
- Storage zählt das echte private `prepare` über einen zusätzlichen Aufruf im Git-Archiv. Die Mengenprobe bleibt mit 300.000 encodierten Bytes unter dem Standard-Batchbytebudget von 16 MiB. Die Byteprobe nutzt einen einzigen Put mit 4.096 beziehungsweise 40.960 encodierten Bytes unter dem 1-MiB-Einzellimit und einem Batchlimit von 4.096 Byte.
- Worker zählt Rahmenlesen, typisierte Dekodierung, Sequenzprüfung, Referenzvektor und Eingabeprüfung vor der Modellinferenz. Das Skript extrahiert die Originalanweisungen und stoppt nach der Prüfung. Die 16-MiB-Rahmengrenze bleibt aktiv. Bei 129 Dokumenten werden 14.937 Byte angefordert und 8.889 Byte gleichzeitig gehalten.
- Der Graph behält in beiden Fällen dieselben 1.000 lebenden Knoten und dieselbe gerichtete Kante. In der zweiten Variante werden davor 9.000 Knoten mit niedrigeren Indizes entfernt. Beide Graphen sind azyklisch. Erfasst wird nur der zusätzliche Heap von `has_cycle`.

Der Produktstand wurde nicht geändert. Die einzige Änderung im Git-Archiv ist der Laborzugriff auf `prepare`. Die Worker-Probe enthält den Originaldecoder und einen aus dem Originalquelltext erzeugten Aufrufpfad ohne die Modellladung.
