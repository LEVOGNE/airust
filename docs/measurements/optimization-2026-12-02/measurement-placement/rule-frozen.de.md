# MEAS1 – Lagebias der Kontrollprogramme

Quelle ist ausschließlich das OPT14-r3-Zeitprogramm A auf 1bfbdee, Paketkennung a2b13ace…; bin/A, bin/A2 und bin/A3 sind byteidentische, getrennte Dateien (SHA-256 siehe policy.json). Beide r3-A-Orakel sind unverändert übernommen. Jeder Prozess führt time mit einem Korpus aus: dieselben 52 Zellen je Korpus, fünf ungezählte Aufrufe und 30 Rohzeiten je Zelle. Zusammen 104 Zellen pro Methode. Keine Heap-Prozesse oder Produktkandidaten.

## Start und Reihenfolge

108 einzelne Prozesse. Pro Runde laufen beide Methoden, in geraden Runden zuerst M1, in ungeraden zuerst M2 (Rundenzählung 0–8). Je Methode wechseln die Korpora ihre Reihenfolge pro Runde; pro Korpus rotiert die Armfolge A/A2/A3, A2/A3/A, A3/A/A2. Jeder Arm steht dreimal an jeder Position je Methode und Korpus. plan.json ist der vollständige verbindliche Ablauf.

M1 startet dieselben drei festen absoluten Dateipfade unter bin/ über alle Runden, mit der geerbten Umgebung ohne AIRUST_LAYOUT_PAD. Der Paketpfad hat dieselbe Länge wie beim r3-Lauf. M2 schreibt vor jedem einzelnen Start eine eigene Kopie in run/exec/NNN/probe, auch für A. NNN ist die dreistellige laufende Prozessnummer; alle absoluten M2-Programmpfade sind gleich lang. Keine Hardlinks. Alle Kopien bleiben bis zum Abschluss erhalten. Vor jedem Start wird das ausführbare Programm gleichartig gelesen und gegen die SHA-256 geprüft. argv außer Programmpfad ist für beide Methoden identisch.

Bei M2 enthält AIRUST_LAYOUT_PAD genau N ASCII-x, auch bei Länge null bleibt der Schlüssel vorhanden. N ist die oberste 12-Bit-Zahl von SHA-256 über die UTF-8-Folge seed + ":" + NNN (Seed in policy.json). Bereich 0–4095, derselbe Ziehungsmechanismus für alle Arme. Die tatsächlichen Längen sind in plan.json vorab eingefroren. Die Reihenfolge und der Seed bleiben auch bei unerwarteten Werten unverändert.

## Entscheidung

Je Prozess und Zelle zuerst Median und p95 der 30 Rohzeiten (Mittel der mittleren zwei, p95 Rang 29). Je Arm, Methode und Zelle dann separat Median der neun Prozessmediane M und Median der neun Prozess-p95 T. Ausgewiesen werden beide Kennzahlen in ns und A2/A sowie A3/A für beide. Der Vergleich erfolgt exakt, vor Rundung, allein auf M:

- M2 besteht genau dann, wenn beide Quotienten in jeder der 104 Zellen einschließlich der Grenzen zwischen 97/100 und 103/100 liegen.
- M1 erfüllt das Bias-Kriterium genau dann, wenn mindestens einer der beiden Quotienten in mindestens einer Zelle strikt außerhalb [20/21, 21/20] liegt. Ein Ausschlag belegt den Effekt unter den festen Startbedingungen. Die Studie trennt die Beiträge von Dateizuordnung, Pfadlänge und Umgebung nicht.
- Beide Urteile getrennt berichten. Keine Ausreißerentfernung und kein Neustart. Fehlende Prozesse, Zeitwerte, falsche Signaturen oder falsche Reihenfolge erlauben kein positives Urteil.
- Bei bestandenem M2 ist das Verfahren für kommende Reihen vorgesehen: OPT03 neu einfrieren mit gleichen Zellen/Grenzen; genau eine neue, bindende OPT14-B2-Reihe r4 mit gleichen Grenzen. Bei verfehltem M2 bleibt OPT14 geschlossen. Beide Folgereihen brauchen eine eigene Freigabe.

## Betrieb und Belege

Vor der ersten Probe Bestätigung und ausdrückliche Freigabe abwarten. Aus dem Paket: uv run --offline --no-project measure.py --freigabe '<Freigabe mit Uhrzeit>'. Prozessprüfung und alle drei testctl-Sperren vor jedem Prozess; Sperren auch während der Prozesse. run/ entsteht exklusiv. Ein Rohprotokoll und stderr je Prozess; sequence.jsonl enthält Start/Ende, Rückgabecode, Last, Arm, Korpus, Runde, Pad, ausführbaren Pfad und Inode. Bei vollständigem Lauf steht die Auswertung in run/result.json. UTC-Zeiten im Journal. Auswertung separat reproduzierbar mit uv run --offline --no-project evaluate.py. Die Vorabprüfung verify.py arbeitet mit künstlichen Daten und Dateikopien.
