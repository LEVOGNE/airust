# HYBRIDCTX3 (mit den geschlossenen Vorgängern HYBRIDCTX1 und HYBRIDCTX2)

Zweig opt/HYBRIDCTX3, Commit db16f960274c2c907ac6d3ddde1f9f29721fb7d6, Basis 9ef5796f6b9f22670530751af49907c7e5641bd0. Gefunden, umgesetzt, gezählt und geprüft vom Chef-Entwickler am 2026-12-05 bei einem eigenen lesenden Durchgang durch Module ohne bisherigen Scan.

`SemanticIndex::hybrid_search` kopierte den Suchkontext der Anfrage (ID- und Metadatenfilter) einmal für den semantischen und noch einmal für den lexikalischen Arm. Die semantischen Optionen werden nach der semantischen Suche jetzt verbraucht (`into_context`, crate-intern), und ihr unveränderter Kontext geht in die lexikalischen Optionen über. Folgt kein lexikalischer Arm, wird er sofort verworfen; ist der semantische Arm aus, bleibt die bisherige Kopie.

DHAT um einen Aufruf von `hybrid_search` aus einem eigenen Programm gegen die öffentliche API (64 Einträge, zweidimensionaler fester Anbieter, Limit 10, 32 Kandidaten), Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus getrennten Archiven der Basis, B aus dem Kandidaten. A und A2 zählen gleich; Ergebnisse (IDs, Score-Bits, beide Ränge, semantische Nutzung, Ausweichgrund) sind in allen Fällen bytegleich. Kein Fall wird schlechter.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| none-both | 130 / 24651 / 17776 | 130 / 24651 / 17776 | 130 / 24651 / 17776 |
| none-lexical | 116 / 16739 / 11544 | 116 / 16739 / 11544 | 116 / 16739 / 11544 |
| none-semantic | 17 / 10920 / 8440 | 17 / 10920 / 8440 | 17 / 10920 / 8440 |
| meta-both | 131 / 19259 / 12056 | 131 / 19259 / 12056 | 128 / 18615 / 12056 |
| meta-lexical | 119 / 17383 / 11544 | 119 / 17383 / 11544 | 119 / 17383 / 11544 |
| meta-semantic | 20 / 11564 / 8440 | 20 / 11564 / 8440 | 20 / 11564 / 8440 |
| ids1-both | 24 / 4204 / 1861 | 24 / 4204 / 1861 | 22 / 3914 / 1861 |
| ids1-lexical | 16 / 3578 / 1861 | 16 / 3578 / 1861 | 16 / 3578 / 1861 |
| ids1-semantic | 10 / 2378 / 1752 | 10 / 2378 / 1752 | 10 / 2378 / 1752 |
| ids1024-both | 2520 / 145691 / 66853 | 2520 / 145691 / 66853 | 1325 / 85171 / 66853 |
| ids1024-lexical | 1311 / 77259 / 66341 | 1311 / 77259 / 66341 | 1311 / 77259 / 66341 |
| ids1024-semantic | 1212 / 71440 / 61272 | 1212 / 71440 / 61272 | 1212 / 71440 / 61272 |

Vorgänger, nach der vor der Zählung festgelegten Regel geschlossen: HYBRIDCTX1 (Commit 9303e04da767631d858d180f9ab25861c02bacb5) hielt den übernommenen Kontext bei rein semantischer Suche bis zum Funktionsende; die Spitze stieg in drei Fällen (bis 61.272 → 68.960 Bytes bei 1.024 IDs). HYBRIDCTX2 (Commit 6eac42c10698c5ee7c70ad6485606b4a176b6524) sollte ihn verwerfen, verdeckte die Variable aber nur (`let context = if … { context } else { None }` verschiebt den alten Wert im Else-Zweig nicht) und zählte genauso. HYBRIDCTX3 verwendet `context.filter(…)`, das den Wert übernimmt und fallen lässt.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| none-both | 130 / 24651 / 17776 | 130 / 24651 / 17776 | 130 / 24651 / 17776 |
| none-lexical | 116 / 16739 / 11544 | 116 / 16739 / 11544 | 116 / 16739 / 11544 |
| none-semantic | 17 / 10920 / 8440 | 17 / 10920 / 8440 | 17 / 10920 / 8440 |
| meta-both | 131 / 19259 / 12056 | 131 / 19259 / 12056 | 128 / 18615 / 12056 |
| meta-lexical | 119 / 17383 / 11544 | 119 / 17383 / 11544 | 119 / 17383 / 11544 |
| meta-semantic | 20 / 11564 / 8440 | 20 / 11564 / 8440 | 20 / 11564 / 9084 |
| ids1-both | 24 / 4204 / 1861 | 24 / 4204 / 1861 | 22 / 3914 / 1861 |
| ids1-lexical | 16 / 3578 / 1861 | 16 / 3578 / 1861 | 16 / 3578 / 1861 |
| ids1-semantic | 10 / 2378 / 1752 | 10 / 2378 / 1752 | 10 / 2378 / 2042 |
| ids1024-both | 2520 / 145691 / 66853 | 2520 / 145691 / 66853 | 1325 / 85171 / 66853 |
| ids1024-lexical | 1311 / 77259 / 66341 | 1311 / 77259 / 66341 | 1311 / 77259 / 66341 |
| ids1024-semantic | 1212 / 71440 / 61272 | 1212 / 71440 / 61272 | 1212 / 71440 / 68960 |

Basis-Orakel: der neue Test `filtered_fusion_equals_the_separately_filtered_arms` (vier Kontexte, vier Gewichtungen; jedes Ergebnis wird gegen die getrennt gefilterten Arme mit eigener RRF-Rechnung und den normierten Gewichten verglichen) besteht auf der Basis. Rotprobe (lexikalischer Arm ohne Kontext, wenn der semantische aus ist): der Test scheitert, nach Rücknahme kein Quelldiff und Einzeltest grün. Ein erster Entwurf des Tests verglich mit den unnormierten Gewichten und scheiterte schon auf der Basis; er wurde vor jeder Kandidatenzählung korrigiert. Keine Zeitmessung.
