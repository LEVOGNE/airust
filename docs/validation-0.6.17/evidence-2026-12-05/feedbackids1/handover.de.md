# FEEDBACKIDS1

Zweig opt/FEEDBACKIDS1, Commit 4b3926e6c7a8f6de1f40dff33904352cd931c889, Basis e2e967dbaaf5a2a5d0f7bbcc721a50ecf0af8d8d (RESTSCAN1 Rang 7). Umgesetzt, gezählt und geprüft vom Chef-Entwickler am 2026-12-05.

`curate_feedback` legte für jede vertrauenswürdige Stimme eine eigene Kopie der Ereignis-ID im Stimmenindex an und klonte die Liste für jede angenommene Reihe ein zweites Mal. Der Index leiht die IDs jetzt aus dem Ledger; nur angenommene Reihen kopieren sie, einmal. Reihen, Reihenfolge der Herkunfts-IDs und Datensatzbytes bleiben gleich.

DHAT um einen Aufruf von `curate_feedback` aus einem eigenen Programm gegen die öffentliche API, Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus getrennten Archiven der Basis, B aus dem Kandidaten. A und A2 zählen gleich; die Ausgaben (vollständiges Datensatz-JSON und Fingerabdruck, sonst der Fehler) sind in allen Fällen bytegleich. Fälle mit 1, 2, 64 und 1.024 Stimmen: angenommen, ohne passenden Trainingsinhalt (unlisted), unter Mindeststimmen (few), unter Mindestabstand (tied). Kein Fall wird schlechter.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| accepted-1 | 41 / 4692 / 3215 | 41 / 4692 / 3215 | 40 / 4649 / 3172 |
| accepted-64 | 190 / 44718 / 23024 | 190 / 44718 / 23024 | 126 / 43022 / 21808 |
| accepted-1024 | 2283 / 660886 / 343664 | 2283 / 660886 / 343664 | 1259 / 633270 / 324208 |
| unlisted-1 | 18 / 2470 / 1779 | 18 / 2470 / 1779 | 17 / 2427 / 1736 |
| unlisted-64 | 95 / 39259 / 20113 | 95 / 39259 / 20113 | 31 / 37563 / 18897 |
| unlisted-1024 | 1067 / 602779 / 307153 | 1067 / 602779 / 307153 | 43 / 575163 / 287697 |
| few-1 | 18 / 2471 / 1779 | 18 / 2471 / 1779 | 17 / 2428 / 1736 |
| few-64 | 95 / 39260 / 20113 | 95 / 39260 / 20113 | 31 / 37564 / 18897 |
| few-1024 | 1067 / 602780 / 307153 | 1067 / 602780 / 307153 | 43 / 575164 / 287697 |
| tied-2 | 20 / 2994 / 1790 | 20 / 2994 / 1790 | 18 / 2940 / 1736 |
| tied-64 | 95 / 39260 / 20113 | 95 / 39260 / 20113 | 31 / 37564 / 18897 |
| tied-1024 | 1067 / 602780 / 307153 | 1067 / 602780 / 307153 | 43 / 575164 / 287697 |

Basis-Orakel: der neue Test `curated_rows_keep_trusted_event_order_and_skip_rejected_pairs` (Reihenfolge der vertrauenswürdigen IDs, eine nicht vertrauenswürdige Stimme dazwischen, verworfene Paare unter Mindeststimmen, unter Mindestabstand und ohne Trainingsinhalt) besteht auf der Basis. Rotprobe (umgekehrte Reihenfolge der IDs): der Test scheitert, nach Rücknahme kein Quelldiff und Einzeltest grün. Keine Zeitmessung.
