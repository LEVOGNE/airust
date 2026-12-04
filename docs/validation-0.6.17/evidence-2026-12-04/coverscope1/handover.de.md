# COVERSCOPE1

Basis 50da046cbeb1d73aaf930d343cd2549e26692772, Kandidat 6caa60c805d512c32ccc011cf10a0287fb5e7666.

Der gleiche scoped_search-Helfer wie bei den lexikalischen und Textquellen erzeugt die Optionen einmal. Instrumentierung, DHAT, Ablauf und Filter stammen aus opt-CTXCOPY1. probe.rs verwendet LexicalCoverageSource. Die Ausgaben umfassen Antworten, alle Fortschrittsmeldungen, jede einzeln erzwungene Unterbrechung sowie Meldung und Kategorie bei Fehler.

Getrennte Archive und Ziele für A, A2, B. 30 Ausgaben bytegleich, A/A2-Zählungen gleich. Keine Zeitmessung. Vorabregel: Steigen angeforderte Bytes oder Spitze in einer Zelle, wird der Kandidat geschlossen.

Kopierte IDs / Metadatenbytes / Allokationen / angeforderte Bytes / Spitzenheap in Bytes.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| lex-none-0 | 0 / 0 / 103 / 17159 / 9184 | 0 / 0 / 103 / 17159 / 9184 | 0 / 0 / 103 / 17159 / 9184 |
| lex-default-0 | 0 / 0 / 103 / 17159 / 9184 | 0 / 0 / 103 / 17159 / 9184 | 0 / 0 / 103 / 17159 / 9184 |
| lex-base-0 | 0 / 348 / 109 / 18771 / 9184 | 0 / 348 / 109 / 18771 / 9184 | 0 / 174 / 106 / 17965 / 9184 |
| lex-request-0 | 0 / 174 / 106 / 17965 / 9184 | 0 / 174 / 106 / 17965 / 9184 | 0 / 174 / 106 / 17965 / 9184 |
| lex-both-0 | 0 / 359 / 111 / 18782 / 9184 | 0 / 359 / 111 / 18782 / 9184 | 0 / 185 / 108 / 17976 / 9184 |
| lex-conflict-0 | 0 / 174 / 13 / 1662 / 954 | 0 / 174 / 13 / 1662 / 954 | 0 / 174 / 13 / 1662 / 954 |
| lex-baseids-0 | 0 / 359 / 111 / 18782 / 9184 | 0 / 359 / 111 / 18782 / 9184 | 0 / 185 / 108 / 17976 / 9184 |
| lex-requestids-0 | 0 / 196 / 111 / 18619 / 9184 | 0 / 196 / 111 / 18619 / 9184 | 0 / 185 / 108 / 17976 / 9184 |
| lex-base-1 | 2 / 348 / 69 / 8905 / 2584 | 2 / 348 / 69 / 8905 / 2584 | 1 / 174 / 64 / 7812 / 2584 |
| lex-request-1 | 1 / 174 / 64 / 7812 / 2584 | 1 / 174 / 64 / 7812 / 2584 | 1 / 174 / 64 / 7812 / 2584 |
| lex-both-1 | 2 / 359 / 72 / 9012 / 2584 | 2 / 359 / 72 / 9012 / 2584 | 1 / 185 / 67 / 7919 / 2584 |
| lex-conflict-1 | 1 / 174 / 16 / 2045 / 1241 | 1 / 174 / 16 / 2045 / 1241 | 1 / 174 / 16 / 2045 / 1241 |
| lex-baseids-1 | 2 / 359 / 71 / 8916 / 2584 | 2 / 359 / 71 / 8916 / 2584 | 1 / 185 / 66 / 7823 / 2584 |
| lex-requestids-1 | 1 / 196 / 69 / 8466 / 2584 | 1 / 196 / 69 / 8466 / 2584 | 1 / 185 / 66 / 7823 / 2584 |
| lex-disjoint-1 | 0 / 0 / 10 / 856 / 384 | 0 / 0 / 10 / 856 / 384 | 0 / 0 / 10 / 856 / 384 |
| lex-base-1024 | 2048 / 348 / 2495 / 133290 / 116666 | 2048 / 348 / 2495 / 133290 / 116666 | 1024 / 174 / 1297 / 75036 / 59937 |
| lex-request-1024 | 1024 / 174 / 1297 / 75036 / 59937 | 1024 / 174 / 1297 / 75036 / 59937 | 1024 / 174 / 1297 / 75036 / 59937 |
| lex-both-1024 | 1025 / 359 / 1265 / 66173 / 59516 | 1025 / 359 / 1265 / 66173 / 59516 | 1 / 185 / 67 / 7919 / 2584 |
| lex-conflict-1024 | 1024 / 174 / 1142 / 109926 / 59356 | 1024 / 174 / 1142 / 109926 / 59356 | 1024 / 174 / 1142 / 109926 / 59356 |
| lex-baseids-1024 | 2048 / 359 / 2497 / 133301 / 116677 | 2048 / 359 / 2497 / 133301 / 116677 | 1024 / 185 / 1299 / 75047 / 59948 |
| lex-requestids-1024 | 1024 / 196 / 1302 / 75690 / 59948 | 1024 / 196 / 1302 / 75690 / 59948 | 1024 / 185 / 1299 / 75047 / 59948 |
| lex-disjoint-1024 | 0 / 0 / 10 / 856 / 384 | 0 / 0 / 10 / 856 / 384 | 0 / 0 / 10 / 856 / 384 |
| lex-none-1-error | 0 / 0 / 5 / 446 / 260 | 0 / 0 / 5 / 446 / 260 | 0 / 0 / 5 / 446 / 260 |
| lex-both-1-error | 1 / 185 / 13 / 1646 / 1252 | 1 / 185 / 13 / 1646 / 1252 | 1 / 185 / 13 / 1646 / 1252 |
| lex-disjoint-1-error | 0 / 0 / 10 / 856 / 384 | 0 / 0 / 10 / 856 / 384 | 0 / 0 / 10 / 856 / 384 |
| lex-conflict-1-error | 1 / 174 / 16 / 2045 / 1241 | 1 / 174 / 16 / 2045 / 1241 | 1 / 174 / 16 / 2045 / 1241 |
| lex-both-1024-tfidf | 1025 / 359 / 1267 / 66352 / 59516 | 1025 / 359 / 1267 / 66352 / 59516 | 1 / 185 / 69 / 8098 / 2756 |
| lex-equal-0 | 0 / 522 / 111 / 18945 / 9184 | 0 / 522 / 111 / 18945 / 9184 | 0 / 348 / 108 / 18139 / 9184 |
| lex-equal-1 | 2 / 522 / 72 / 9175 / 2584 | 2 / 522 / 72 / 9175 / 2584 | 1 / 348 / 67 / 8082 / 2584 |
| lex-equal-1024 | 2048 / 522 / 2431 / 184280 / 93850 | 2048 / 522 / 2431 / 184280 / 93850 | 1024 / 348 / 1233 / 126026 / 59356 |

Basis-Orakel grün, gezielte Fehlervariante rot, nach Rücknahme leerer Quelldiff und Einzeltest grün.

Quick 20261204T133023Z-caaf7a58 auf dem Kandidaten bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1085 bestanden, 3 ignoriert), fuzz-lexical/short.
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
