# CACHELOAD1

Lokaler Zweig `opt/CACHELOAD1`, Commit `4a046ca6d1e38011013c084803301115ffc75428` auf `f95a6c00b74660b69527e3b453f6900cd9ecf0f5`. Der Decoder prüft weiterhin Quellen, Dokumentzahl, Zugehörigkeit der IDs, normalisierten Text und Kopflängen. Bei der anschließenden Vorbereitung entfällt der zweite Durchgang für diese Prüfungen. Die Prüfung auf mehrfach gelesene Cache-IDs, die Termprüfung und die Summenprüfung bleiben an ihrer bisherigen Position hinter der vollständigen Dekodierung. Die Originale wechseln erst nach erfolgreicher Prüfung den Besitzer.

| Tatsächliche Zählpunkte je Ladevorgang, 2.048 Dokumente | Basis | Kandidat |
|---|---:|---:|
| Unicode-Zeichen im Decoder | 29.610 | 29.610 |
| Unicode-Zeichen in der zweiten Textlängenprüfung | 29.610 | 0 |
| Einträge im Quellenverzeichnis beim Dekodieren | 2.048 | 2.048 |
| Einträge im zusätzlichen ID-Set der Vorbereitung | 2.048 | 0 |
| Einträge im vorbereiteten Dokumentverzeichnis | 2.048 | 2.048 |
| Einträge zur Vektorprüfung, nur semantischer Cache | 2.048 | 2.048 |

Lexikalisches und semantisches Laden ergaben dieselbe Einsparung. Die Zähler sind ausschließlich in Laborkopien angebracht. Die Suchsignaturen mit Reihenfolge, Scorebits und Treffertermen stimmen byteweise zwischen beiden Armen überein. Für den semantischen Cache sind zusätzlich sämtliche Vektorbits der 2.048 Einträge gleich. In jedem Arm entsprechen die erneut gespeicherten Cache-Bytes dem Ausgangsbestand. Auch zwischen den Armen stimmen sie überein. Es wurde keine Zeit gemessen.

Der Test mit neu berechneten Prüfsummen prüft die konkreten Fehlervarianten bei doppelten Original- und Cache-IDs, unbekannter ID, ungültigem Term, falscher Frequenzsumme und falscher Zeichenzahl, auch in Kombination. Jeder zurückgegebene Fehler lässt die Originale vollständig beim Aufrufer. Basis und Kandidat bestehen. Fehlt die Duplikatprüfung im vorbereiteten Verzeichnis, scheitert der Test beim Wiederaufbau. Der eigenständige Build und die Fehlerstelle stehen in rot.log.

Quick `20261203T015147Z-2008f22e` ist grün. Alle acht Bereiche liefen frisch, beide Clippy-Konfigurationen eingeschlossen. Standardtests 271 bestanden, alle Features 1.020 bestanden und drei regulär ignoriert. Keine ausgelassenen Bereiche oder Lücken im Quick. Der zusätzliche Basislauf umfasst den Fehlerreihenfolge-Test und alle zehn Cache-Integrationstests. Eigene Cargo-Ziele, nice 19, vier Baujobs. Rohdaten liegen in count/, weitere Prüfprotokolle neben dieser Datei.
- Zusätzlicher Lauf fuzz-lexical/short (20261203T021053Z-841a3df0) mit 974 Ausführungen. Im Budget kein Artefakt.
