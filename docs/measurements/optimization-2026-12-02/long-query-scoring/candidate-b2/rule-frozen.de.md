# OPT14 · Entscheidungsregel für das Tagesfenster

A ist 1bfbdee61a5cc3079f67289fcda553bb3026ef73, B ist ff21778eaf377953e52b17804f5de50e7a8e2959. A2 ist eine bytegleiche Kopie von A. Beide Arme laufen auf x86_64 unter demselben Releaseprofil mit einem Codegen-Unit und Thin LTO. Die Produktbibliothek verwendet ihre Konfiguration ohne Default-Features mit advanced-search in allen Armen. Die aufgelösten Abhängigkeiten des Laborprogramms sind für beide Arme identisch.

## Eingaben und Gleichheit

Die beiden regulären Korpora und die Abfragen w1, w3 und w32 stammen aus OPT12 (Seed für excerpt=512). w8 und w16 verwenden dieselbe Abfrageformel. Eine Breite bezeichnet die Zahl der gezogenen Wörter. Wiederholungen bleiben erhalten. Die Orakeldateien enthalten zusätzlich IDs, Score-Bits und matched_terms bei genau vier und fünf verschiedenen bekannten Wörtern auf jedem Originalkorpus. Diese Grenzfälle laufen ausschließlich im Orakelmodus. Die unabhängige Korrektheitsreihe prüft zusätzlich jede tatsächliche Zahl bekannter Terme von 0 bis 33.

w8_reject und w32_reject verwenden dieselben Anfragen wie w8 und w32. Ein Kontext mit einer nicht vorhandenen ID verwirft alle Kandidaten; jede Trefferfolge muss leer sein.

Die beiden Seltenheitsfälle verwenden je Korpus eine eigene Ableitung. 32 zusätzliche Wörter stehen gemeinsam in Dokument 0. Weitere 32 zusätzliche Wörter stehen einzeln in den Dokumenten 1 bis 32. Die regulären Messzellen verwenden das Original. Die Identität umfasst jedes Dokument in Erzeugungsreihenfolge mit vollständiger ID und vollständigem Text. Pro Feld wird vor den UTF-8-Bytes die Länge als Little-Endian-u64 gehasht. Jede der 30 Trefferfolgen je Zelle hat eine eigene SHA-256-Signatur über Rangfolge, ID, Score-Bits und matched_terms im JSON-Format. Die Dateien unter oracle/ enthalten die Vergleichswerte beider Produktstände.

## Zeit und Heap

Jeder Zeitprozess baut den Index selbst auf. Eine TF-IDF-Suche über den gesamten Wortschatz befüllt die Dokumentnormen vor den Zellen. Vor jeder Zelle stehen fünf ungezählte Aufwärmanfragen. Die Messung umfasst einen synchronen Aufruf von search_with_options bis zur vollständig aufgebauten Trefferliste. Hashbildung und Freigabe der Treffer erfolgen anschließend. Keine Modell-, MCP-, Start- oder Indexbauzeiten.

Je Runde und Korpus laufen drei Prozesse. Die Armfolge rotiert über A/A2/B, A2/B/A und B/A/A2. Die Korpusreihenfolge wechselt je Runde. Neun Runden ergeben 54 Zeitprozesse mit je 52 Zellen und 30 Rohzeiten je Zelle. Für jeden Prozess gelten der Median und der 29. geordnete von 30 Werten als p95. Über die neun Prozesswerte wird für beide Kennzahlen der Median gebildet. Bei gerader Stichprobe gilt der Mittelwert der mittleren beiden Werte.

Vier getrennte Heap-Prozesse folgen nach der Zeitreihe, je Korpus einer für A und einer für B. Sie verwenden denselben Treibercode mit dhat 0.3.3, einen vorgebauten Index und denselben Aufwärmablauf. Für jede der 30 Anfragen wird nach dem Aufwärmen ein neuer Profiler gestartet. Direkt nach der Rückgabe, bei noch lebender Trefferliste, werden max_bytes und total_bytes gelesen. Ausgewiesen werden beide absoluten Bytewerte je Anfrage für A und B. Die Grenze gilt für jedes der 30 Anfragepaare einzeln. Speicher des vorgebauten Index, Stack und RSS liegen außerhalb dieser Größe. Die Zeitbinärdateien verwenden den Systemallocator.

## Entscheidung

- Für jede der 104 Zellen müssen beide A2/A-Zeitverhältnisse einschließlich der Grenzen zwischen 1/1,10 und 1,10 liegen. Eine Bandverletzung oder unvollständige Reihe ergibt „nicht entscheidbar“. Eine Abweichung vom Orakel stoppt den Lauf.
- Alle acht w32-Zellen müssen beim Median der Prozessmediane B/A ≤ 0,90 erreichen und in mindestens sieben der neun gepaarten Runden einen kleineren Prozessmedian haben. w16 wird mit derselben Definition je Zelle berichtet.
- In w1, w3, w8, w8_reject, w32_reject, w8_partial, w32_partial, w8_text, w32_text und beiden Seltenheitsfällen dürfen beide B/A-Zeitverhältnisse je Zelle höchstens 1,10 betragen. Jeder langsamere Median und jedes langsamere p95 wird auch unterhalb der Grenze markiert.
- Der Spitzen-Live-Heap darf bei w1, w3 und beiden Seltenheitsfällen entweder höchstens ×1,10 oder höchstens 1.024 Byte zusätzlich betragen. Bei w16, w32 und w32_reject gilt höchstens ×3,0. Für w8 und w8_reject werden beide Speichergrößen berichtet.
- Alle Vergleiche erfolgen mit exakten Brüchen. Ein Go erfordert sämtliche Gleichheits-, Kontroll-, Kosten-, Speicher- und w32-Gewinnbedingungen. Ein entschiedener Lauf mit einer gerissenen Kandidatengrenze ergibt „kein Go“.

## Ausführung

Der Chef-Entwickler bestätigt den Paket-Hash und gibt die Zeitmessung in seinem Tagesfenster ausdrücklich frei. Danach aus diesem Verzeichnis starten:

~~~bash
uv run --offline --no-project measure.py --freigabe '<Freigabenachricht mit Uhrzeit aus <thread>>'
~~~

Der Treiber prüft die eingefrorenen Dateien, kontrolliert Lastkonflikte vor jedem Prozess und testctl-Sperren auch während der Prozesse. Er legt run/ exklusiv neu an. Rohdaten, stderr und die Armfolge bleiben bei Abbruch erhalten. Eine unvollständige oder abweichende Reihe erlaubt keine Annahme. Der Schlussbericht steht bei vollständigem Lauf unter run/result.json. Ein erneuter Build in einer neuen Ausgabe ist mit build.sh möglich. Für die Messung gelten die eingefrorenen Binärdateien.

## Fassung 3

Die 32 neuen Zellen kombinieren beide Korpora, beide Algorithmen und beide Limits mit w8/w32 und zwei Filterwegen. Für beide Zeitkennzahlen gilt einzeln B/A ≤ 1,10. Heap wird je Anfrage ausgewiesen. Für den Teilkontext sind IDs mit Dokumentnummer modulo 10 gleich null zugelassen. Abfragen entsprechen dem unbeschränkten Pendant. Das Orakel zählt vor dem Limit sowohl alle Kandidaten als auch die tatsächlich zugelassenen Treffer und vergleicht deren IDs mit der unabhängigen Modulo-Auswahl.

Für die öffentliche Textsuche stammt jede Abfrage aus Dokument (j × 137) modulo Korpusgröße. Die ersten beiden Wörter bilden eine Pflichtphrase, die übrigen Wörter bis zur Breite 8 bzw. 32 sind mit Any verknüpft. Die Pflichtphrase begrenzt die Treffer. Der separate Korrektheitstest prüft zusätzlich All und eine abgeschnittene Phrasenliste. Eine Phrase liefert höchstens eine Spanne. Ein Treffer ist durch das Quelldokument sichergestellt. Das Orakel umfasst Reihenfolge, ID, Score-Bits, passende Wörter sowie Phrasenterme, Byte-Spannen und Begrenzungskennzeichen. Die zusätzliche Textindex-Erzeugung, Normaufwärmung und Abfragevorbereitung liegen außerhalb der Proben. Operatorprüfung und Phrasenbelege sind Bestandteil des öffentlichen Aufrufs. Die Zahl der Betreiberstarts bleibt eins, 54 Zeit- und vier Heapprozesse. Nur ein separates ausdrückliches Frei für diesen Hash erlaubt den Start.
