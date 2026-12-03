# WEBSMALL1 auf 75066e4

- 1283750a: Ohne Filter oder mit leerem Filter begrenzen zwei Indizes die Seite direkt im Slice. Bei nichtleerem Filter zählt der Handler alle Treffer und übernimmt nur die angeforderte Seite.
- 82a670cf: Nur der genaue Präfix "/settings " löst die Theme-Abfrage aus. Die normale Chatroute und die Einstellungen verwenden dieselben Handler wie auf der Basis.

## Deterministische Zählung

DHAT beobachtete je Aufruf des Listenhandlers den Rust-Heap nach dem Aufbau von 4.096 Einträgen. Offset 128, Limit 5. Die Ausgabe des Handlers wird erst nach dem Zählen serialisiert und komplett mit der Basis verglichen. Jede Zelle lief zweimal.

| Filter | Allokationen A → B | Kumulierte Byte A → B | Spitzenheap in Byte A → B |
|---|---:|---:|---:|
| fehlt | 12 → 11 | 65.981 → 445 | 65.981 → 445 |
| leer | 4.118 → 11 | 191.783 → 445 | 65.981 → 445 |
| 東京, alle treffen | 4.119 → 4.109 | 191.789 → 61.229 | 65.981 → 658 |
| absent, keine Treffer | 12.289 → 12.289 | 156.420 → 156.420 | 30 → 30 |

Der SQLite-Trace zählt alle Anweisungen des Queryhandlers mit aktivem Chat. Normale Frage und "/settingsx red": je 9 → 8. "/settings red" und "/settings theme light": je 10 → 10. Das Zählprogramm verwendet einen Zustand ohne Agenten, der Gleichheitstest initialisiert die regulären Testagenten. Nur im Zählprogramm ist die Datenbankverbindung für den SQLite-Trace sichtbar.

## Kontrollen

Zwei Referenztests auf Basis und Kandidat grün. Getestet wurden die kompletten JSON-Bytes über 42 Filter-/Seitenkombinationen (einschließlich Unicode, null und usize::MAX), sowie Antworten, Settings und die fachlichen Chatfelder mit fehlendem und hellem Theme. Fehlervariante 1 nummeriert jede ungefilterte Seite bei null; Fehlervariante 2 akzeptiert auch "/settingsx red". Beide scheitern in der passenden Zusicherung. Die Zeitstempel neu angelegter Chatnachrichten sind nicht Bestandteil des Inhaltsvergleichs.

quick --candidate 20261203T025807Z-cccaf946 bestand im zweigeigenen Target. Acht Bereiche ausgeführt, darunter Clippy default und all-features. Keine Übernahme, keine übersprungenen Bereiche, keine Lücke. Drei Einzeltests im All-Features-Satz sind als ignored markiert.
