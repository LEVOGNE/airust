# CTLFUZZ1, Unterlage für Schritt 2

## Ladezeit im frischen Status

Quelle ist der frische Kandidaten-Quick `20261217T022426Z-453ddf82`
(`5f4bdff`, `local-lab/opt-BOTFINISH1/quick-state/logs/`).
Brutto bezeichnet die Zeit des Fuzz-Programms einschließlich Initialisierung,
ohne den Cargo-Bau. libFuzzer protokolliert bei `INITED` keine Uhrzeit.
Die Schranken ergeben sich aus dem ersten danach verfügbaren positiven
`exec/s` und dem Zähler zu diesem Zeitpunkt. Die in libfuzzer-sys 0.4.13 enthaltene Fuzzer-Version rundet
die seit Prozessstart verstrichenen Sekunden und die Division jeweils ab
(`FuzzerInternal.h`, `secondsSinceProcessStartUp` und `execPerSec`).
`exec/s: 0` allein erlaubt keine belastbare Zeitangabe.

| Ziel | INITED | DONE | Brutto s | Initialisierung |
| --- | ---: | ---: | ---: | --- |
| lexical | 974 | 2.888 | 68,6 | 23 bis unter 24 s, Rate 42 schon bei INITED |
| knowledge | 7 | 7.291 | 61,4 | unter 13 s, abgeleitete Obergrenze |
| memory | 2 | 57.917 | 61,1 | unter 15 s, abgeleitete Obergrenze |
| mcp | 5 | 3.121 | 61,2 | unter 17 s, abgeleitete Obergrenze |
| model-worker | 2 | 1.659.317 | 61,1 | unter 17 s, abgeleitete Obergrenze |
| pdf | 1.519 | 1.519 | 98,3 | rund 98 s, der gesamte Lauf bestand aus Korpuswiedergabe |

Die fünf Ziele außer PDF führten in diesem frischen Lauf nach
`INITED` weitere Eingaben aus. Welche Teilkosten vor `INITED` vom Lesen
oder vom Ausführen der Seeds stammen, lässt sich aus den Logs nicht ablesen.

## Variante A – eigenes Kurzkorpus pro Lauf

Für `short` eine kleine Liste mit unverzichtbaren Regressions-Seeds
festlegen. Sie bleibt je Ziel versioniert und referenziert die vorhandenen
Seeds über Inhaltshashes. Für die zusätzliche Breite aus den verbleibenden
Seeds eine feste, nach Inhaltshash geordnete Auswahl bis zu vorab
festgelegtem Datei- und Bytebudget kopieren. Änderungen der Referenzliste,
das Auswahlbudget und der Hash der tatsächlich gestarteten Auswahl gehören
ins Protokoll. Pfad, Dateisystemreihenfolge und Zeitpunkt beeinflussen die
Auswahl dann nicht. Die Liste gehört in ein isoliertes Laufverzeichnis,
damit der Fuzzer dort neue Einheiten schreiben kann. Die Git-Seeds, das
große Korpus und die Tiefenläufe behalten ihre bisherigen Eingaben.

Ein Bytelimit allein begrenzt die Startzeit nicht. Die Auswahl muss einmal
mit den Laufzeiten und den betroffenen Parserpfaden abgeglichen werden.
Eine Abnahme sollte je Ziel zeigen, welche Regressionsfälle kurz weiter
laufen, wie viele Ausführungen nach `INITED` übrig bleiben und wie lange
das Budget einschließlich Initialisierung dauert.

## Variante B – Suche ab INITED

Das bestehende Korpus bleibt vollständig. Beim Lesen des
`INITED`-Markers startet ein eigener Suchzeitgeber. Ein hartes Zeitlimit
für Bau, Korpus und Suche gilt unabhängig davon weiter. Der Controller muss
dazu die laufende Ausgabe überwachen, einen regulär ausgeschöpften
Suchzeitgeber von einem Abbruch des Profils unterscheiden und Exit-Code,
Schlussstatistik und Artefakte dabei vollständig einlesen. Falls der
Korpusstart die harte Grenze erreicht, geht die Prüfung als unvollständig
in den Bericht ein.

Auf dem gezeigten PDF-Lauf ergäben 98,3 Sekunden bis zum Start plus 60
Sekunden Suche rechnerisch rund 158 Sekunden Fuzzer-Laufzeit. Der Cargo-Bau
käme hinzu. Das ist eine Abschätzung aus dem Log. Mehrkosten und die
Wandzeit eines solchen Laufs wurden noch nicht gemessen. Die kleine
reproduzierbare Auswahl aus Variante A hält den Quick kürzer und lässt
die vollständige Wiedergabe in den Tiefenläufen.

Der erste PROCCLAIM1-Quick `20261217T031506Z-0ab4174f` gehört wegen
einer Lastpause nicht in die Ladezeittabelle. Der lexikalische Fuzzer
meldete dieselbe Einheitenzahl bei `INITED` und `DONE` und schrieb
nach 407 Sekunden Prozesspause ein gleich lang gemessenes
`slow-unit`-Artefakt. Der Controller wertete es bereits als Fehler.
