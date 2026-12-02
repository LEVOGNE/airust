# OPT03 · Entwurf der Postings-Vorstudie im selben Prozess

Stand 02.12.2026. Vorab festgelegter Entwurf für den kurzen Probelauf. AIRust gibt den Probelauf separat frei. Das Einfrieren der Hauptreihe folgt frühestens nach dem Probelauf. Dessen Werte gehen weder in die Grenzwahl noch in die Hauptreihe ein.

## Fragestellung

Kann eine Speicherform die Kosten des Anhängens und den Live-Heap senken und gleichzeitig die Lese- und Änderungskosten von `tree` einhalten? In MEAS1 unterschieden sich bytegleiche Programme bei getrennten Starts systematisch. Der neue Vergleich bildet Verhältnisse ausschließlich innerhalb desselben Prozesses. Die Kontrolle zeigt weiterhin nur die Wiederholbarkeit desselben Codes. Auch bei bestandener Kontrolle kann sich die Codeausrichtung der unterschiedlichen Implementierungen auswirken.

## Eingaben und Ablauf

Korpora, Generator, Schreiboperationen, Abfragen, Häufigkeiten, Orakel und fachliche Grenzen stammen aus [4f6b08be](../postings/MESSREGEL.md). Pro Prozess entstehen ein Korpus, fünf Operationsfolgen, acht Abfragesätze und der Startwert des normalen Hashers. Jede Form liest dieselben Eingaben. Jede Einzelprobe baut einen neuen Index dieser Form auf. Nur ein Index wird zur Zeit gemessen.

- Fünf Prozesswiederholungen je Korpus. Die Korpora rotieren zwischen den Runden. In jeder Lesezelle treten `tree`, `tree2`, `pairs`, `seq_tree` und `ordinal_pairs` an. Bei Schreiboperationen entfällt das nur lesende `ordinal_pairs`. Beide Kontrollarme rufen dieselbe Rust-Instanziierung für `Tree` aus derselben Programmdatei auf.
- Die Startposition ist (Prozessrunde + Zellnummer + Probennummer) modulo Anzahl der Arme. Nach einer Position kommen die übrigen Arme zyklisch an die Reihe. Es gibt 31 gezählte Proben je Arm und Zelle. Die drei Korpora ergeben 15 Zeitprozesse und anschließend drei Prozesse für die Heap-Zählung. Der Heap-Prozess rotiert die Formen nach Korpus und misst auch den zweiten Baum.
- Damit Lesen auch auf einem zuvor veränderten Index erfolgt, spielt jeder frische schreibbare Index die vorangegangenen Schreibfälle je zweimal einschließlich Rücksetzen nach. Die Lesezellen folgen allen fünf Schreibfällen. Die Zahl der vorangegangenen Änderungen ist dadurch für eine Zelle fest. Bei Schreibzellen kommt ein ungezählter Durchgang des aktuellen Falls hinzu. Bei Lesen dient die vollständige Orakelabfrage zum Aufwärmen. Der bisherige Treiber hatte die Änderungsgeschichte über alle 31 Proben fortgeschrieben. Ergebnisse beider Studien werden getrennt gehalten.
- Vor der ersten gezählten Leseprobe wird die Anzahl der Abfragewiederholungen einmal pro Prozess und Zelle am Baum auf rund 20 ms geeicht. Alle Formen verwenden denselben Wert. Erzeugen der Eingaben, Indexaufbau, Vorbelastung, Orakelprüfung, Rücksetzen und Ausgabe liegen außerhalb der erfassten Zeit. Bei `write_insert_remove` und `write_replace` zählen auch die im ursprünglichen Operationsblock enthaltenen Gegenoperationen.
- Alle 12 Orakeldateien stammen aus der alten Liste. Jede Zeile muss zur geplanten Rotation passen und dieselbe Prüfsumme oder Änderungszahl, Einheit und Anzahl von Operationen liefern. Fehlende, doppelte oder unpassende Proben, Fehlerexit oder fehlende Heap-Daten machen die Hauptreihe insgesamt nicht entscheidbar. Rohdateien und Prozessprotokoll bleiben erhalten. Keine Auswahl nach Laufzeit, keine Ausreißerentfernung.

## Entscheidung

Für jede Zelle und Form wird je Prozess der Median der 31 Zeiten je Operation gebildet und durch den Baummedian **desselben Prozesses** geteilt. Berichtet wird der Median dieser fünf Verhältnisse. Dasselbe Verfahren gilt für `tree2/tree`. Exakte Brüche entscheiden vor der Rundung. Das Kontrollband ist einschließlich der Grenzen **[0,97; 1,03]**. Liegt die Kontrolle außerhalb, bleibt genau diese Zelle unklar.

| Zelle je Korpus | Größe | Höchstwert Form/Baum |
|---|---|---:|
| `iterate_df1/10/100/1000/10000`, `collect_w1/3/32` | Zeit je Anfrage | 1,05 |
| `write_insert_remove`, `write_high_df`, `write_replace` | Zeit je Dokument bzw. Ersetzung | 1,10 |
| `write_append`, `write_append_high_df` | Zeit je Dokument | 0,85 |
| Live-Heap der Postings auf `base` | Bytes der gefüllten Struktur abzüglich leerer Hülle, einschließlich Ordinalverwaltung | 0,70 |

Die Heapgröße wird wie bisher per DHAT gezählt. Ihr Baum-Doppel auf `base` muss ebenfalls im Kontrollband liegen. Alle drei Korpora werden einschließlich der Werte nach `shrink_to_fit` berichtet. Jede langsamere Zeit-Zelle bleibt sichtbar, auch bei ungültiger Kontrolle.

Eine schreibbare Form erhält ein Go, wenn alle 39 Zeit-Zellen und der Heap entscheiden und ihre Grenzen halten. Eine Überschreitung mit gültiger Kontrolle ergibt für diese Form kein Go. In den übrigen Fällen bleibt sie nicht entscheidbar. Gesamt-Go bei mindestens einer qualifizierten schreibbaren Form, kein Go bei zwei entschiedenen Fehlschlägen. Für `ordinal_pairs` gibt es getrennt nur ein Urteil über die 24 Lesezellen und den Heap.

## Laufzeit und Zeitlimit

Geändert nach dem Pilot und vor der ersten Probe der Hauptreihe (AIRust, 02.12. 09:39). Zellen, Grenzen, Kontrollband und Auswertung bleiben unverändert.

- **Zeitlimit je Prozess 2.700 s** statt 900 s.
  - Grund ist die Hochrechnung aus dem Pilot: 70 Proben je Prozess dort, 1.860 in der Hauptreihe.
  - `base` 29,9 s → etwa 795 s, `long_documents` 29,3 s → etwa 780 s, `more_documents` 37,6 s → etwa 1.000 s.
  - 2.700 s sind etwa das 2,7-Fache des größten Werts. Das fängt Streuung und Last ab und begrenzt trotzdem einen hängenden Prozess.
- **Warten zwischen Prozessen statt Abbruch:** Vor jedem Prozess prüft der Treiber Teststeuerungssperren und fremde Läufe (`preflight.sh --work`).
  - Ist etwas belegt, wartet er und prüft alle 15 s erneut, höchstens 60 Minuten. Wartezeit und Gründe stehen je Prozess im Protokoll (`vor.gewartet_s`, `vor.wartegruende`).
  - Erst danach bricht er ab.
  - Beim Start der Reihe bricht er wie bisher sofort ab, wenn etwas belegt ist.
  - Die Verhältnisse entstehen nur innerhalb eines Prozesses, eine Pause zwischen Prozessen verzerrt also nichts.
- **Erwartete Dauer:** etwa 3 h 35 min für die 15 Zeitprozesse plus 3 Heapprozesse.
- **Start spätestens um 00:00**, damit die Reihe vor der Routine um 06:00 endet.

## Kurzer Probelauf und Nachweis

Der Pilot verwendet je einen Prozess für `base`, `long_documents` und `more_documents`. Pro Korpus laufen fünf Rotationen für eine kurze Suche (`iterate_df1`), eine breite Suche (`collect_w32`) und Anhängen (`write_append`). Alle zutreffenden Formen laufen mit. Nur `tree` und `tree2` geben Zeitwerte aus. Die Auswertung nennt die neun Kontrollverhältnisse und je Zelle die Lage im vorab festgelegten Band. Die übrigen 30 Zeit-Zellen werden erst in der Hauptreihe geprüft. Es gibt weder eine Kandidatenwertung noch eine Heap-Messung im Pilot.

Freigegebener Pilotaufruf: `uv run --offline --no-project measure.py pilot --freigabe '<Freigabe mit Uhrzeit>'`. Der Treiber prüft Prozessliste und Teststeuerungssperren in AIRust, airust-opt und einem weiteren Projekt auf dem Host vor jedem Prozess (Hauptreihe: Warten statt Abbruch, siehe oben). Der Hauptlauf erfordert zusätzlich die zu prüfende Liste `frozen.sha256`. Getrennte Ausgabeordner `pilotlauf/` und `hauptreihe/` werden exklusiv angelegt. `auswerten.py pilot pilotlauf` bzw. `auswerten.py series hauptreihe` erlauben die unabhängige Neuauswertung aus den Rohdaten.

[Orakel und Korrektheitsprotokoll](correctness/) · [Treiber](measure.py) · [Auswertung](auswerten.py) · [Rust-Programm](src/main.rs)
