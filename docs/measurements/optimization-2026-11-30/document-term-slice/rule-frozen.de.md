# OPT-03 Stufe 2 · Speicherbedarf der Termtabelle pro Dokument

Basis A ist fbd9ff3991dd136011d1d33f36923afaa89d105f, Kandidat B ist 009f051c2fa744445a0080c1ec3746a7a75c3b98. Gegenstand ist die lokale Termtabelle des lexikalischen In-Memory-Index. Nur die neuen A/B-Proben zählen. Die Zahlen aus Stufe 1 beschreiben die Ausgangslage.

## Arbeitslast

Der Generator und das Speicherprogramm sind bytegleich zu Stufe 1 (`opt-OPT-03/heap/src/main.rs`). Es gelten die ursprünglichen Dokument-IDs, Texte, Metadaten, Wortbreiten, Seeds und die Reihenfolge:

| Form | Dokumente | Tokens/Dokument | Vokabular | Wortbreite |
|---|---:|---:|---:|---:|
| base | 20.000 | 40 | 2.000 | 6 |
| metadata | 20.000 | 40 | 2.000 | 6 |
| wide_vocabulary | 20.000 | 40 | 200.000 | 6 |
| repetitive | 20.000 | 160 | 20 | 6 |
| more_documents | 80.000 | 10 | 2.000 | 6 |
| long_words | 20.000 | 40 | 2.000 | 24 |
| long_documents | 5.000 | 160 | 2.000 | 6 |
| single_word | 80.000 | 1 | 2.000 | 6 |

Nur `metadata` trägt das zusätzliche Metadatenobjekt. Es gilt das Default-Speichermodell ohne optionale AIRust-Features. Beide Arme verwenden denselben Compiler, Profil, Zielrechner und dieselben direkten Werkzeugabhängigkeiten. Die lokalen Programme unter `meter-{base,candidate}` werden im Release-Profil mit gesperrter Abhängigkeitsliste gebaut. Programmidentitäten und Quellen vor Beginn gegen die hinterlegten Prüfsummen kontrollieren.

## Ablauf je Form

1. **Live-Heap.** Ein frischer DHAT-Prozess je Arm. Bei geradem nullbasiertem Formindex A/B, sonst B/A. Primärwert ist `heap.index_live_bytes` unmittelbar nach `Engine::from_entries`, solange der Index lebt. Eingangsbytes, Blöcke und Spitzenwert seit Generatorstart separat ausweisen. Die Bytes des Eingabevektors vor dem Aufbau sind keine abzuziehende Konstante. Beide Rohprofile aufbewahren.
2. **Residenter Speicher.** Sieben Paare unabhängiger Prozesse mit Systemallocator. Für Paar 0, 2, 4, 6 A/B, sonst B/A. Je Prozess einmal `VmRSS` in KiB nach Aufbau am lebenden Index lesen. Auch `RssAnon` und `VmHWM` ausgeben. Median, Maximum und alle Paardifferenzen ausweisen. Ein höheres RSS bleibt im Bericht sichtbar.
3. **Aufbau und Abfragen.** Wieder sieben frische Paare in derselben alternierenden Reihenfolge, eigener Prozess je Arm und Paar, Systemallocator. Je Prozess ein Aufwärmaufbau und fünf gezählte Aufbauten. Die monotone Uhr umfasst `Engine::from_entries`, einschließlich des Indexaufbaus aus besessenen Einträgen. Generator, vorherige Freigabe und Ausgabe liegen außerhalb. Der letzte Index bleibt für die warmen Abfragen erhalten.
4. **Warme Suche.** Erst BM25, dann TF-IDF, ohne Kontextfilter, Limit 10. Pro Algorithmus die acht festen Suchtexte einmal aufwärmen und fünfmal in derselben Reihenfolge abfragen. Die Fälle sind erster und letzter Vokabulareintrag, dreifache Wiederholung von Term 1, Folgen mit 3, 32 und 320 Termen, ein fehlendes Wort, dann fehlendes Wort mit Term 7. Bei kleinem Vokabular werden die nummerierten Terme modulo Vokabulargröße wiederholt. Die Uhr umfasst den öffentlichen `search_with_options`-Aufruf einschließlich Treffererzeugung. Signatur, Freigabe der Treffer und Protokollausgabe folgen außerhalb. Geordnete IDs, Score-Bits und passende Terme müssen je gezählter Anfrage der Aufwärmreferenz und zwischen A und B entsprechen.

Nur nach ausdrücklicher Freigabe im ruhigen Fenster messen. Ein Prozess zur Zeit. Hostlast und Sperrzustand je Prozess protokollieren, bei der Zeitreihe zusätzlich die Last je einzelner Probe. Je Form Identität von Einträgen, Tokens, Vokabular, Posting-Paaren, Text- und ID-Bytes kontrollieren. Rohwerte, Teilproben, Profile und unvollständige Zellen bleiben erhalten. Bei Fehler, Ruheanordnung, fehlenden Zellen oder Signaturabweichung ist die Reihe unvollständig. Keine Wiederholungen oder Austausch einzelner Proben.

## Entscheidung

Je Form drei Kostengrenzen: Aufbau-p95 aus 35 Werten, BM25-Such-p95 und TF-IDF-Such-p95 aus je 280 gleich gewichteten Einzelanfragen. Jeweils nullbasierter Rang `ceil((n−1)·0,95)` der aufsteigenden Werte. p95(B)/p95(A) muss in allen 24 Zellen höchstens 1,10 betragen. Zusätzlich Median und p95 je Suchfall und Algorithmus, höhere Zeiten, höheres RSS und alle höheren Speicherwerte ausweisen. Median bei gerader Anzahl als arithmetisches Mittel der beiden mittleren Werte.

Ein Speichergewinn ist je Form nur bei strikt weniger Live-Heap-Bytes nachgewiesen. Alle acht absoluten Differenzen und Verhältnisse ausweisen. Eine Aussage über alle acht Korpora setzt acht Rückgänge und 24 bestandene Kostengrenzen voraus. Aus weniger Heap folgt keine Aussage über RSS. Die Leistungsregel ergänzt die getrennte bitgenaue Korrektheitsprüfung.
