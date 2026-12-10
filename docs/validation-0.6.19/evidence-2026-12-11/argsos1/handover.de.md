# ARGSOS1

Basis `18c5356be378e2cc596fc0436365b63472a3e450`. Kandidat `5de23f727671497328b9f9b6286e8d55e725bfbe` auf `opt/ARGSOS1`.

Alle drei Programme lesen Argumente über `args_os()`. MCP und Merge übernehmen Dateipfade als `PathBuf`. Ungültige Textargumente nehmen den bisherigen CLI-Fehlerweg. Bei MCP bleibt stdout leer. `airust` hat keine Dateipfade im Argumentvektor. Die beiden bestehenden Pfadabfragen aus stdin übernehmen auf Unix auch Nicht-UTF-8-Bytes. Bei UTF-8 bleibt das bestehende Trimmen erhalten. Bei einem Nicht-UTF-8-Pfad wird nur der Zeilenabschluss entfernt. Pfade werden bei Bedarf verlustbehaftet angezeigt.

## Orakel

23 feste UTF-8-Aufrufe auf getrennt gebauter Basis und Kandidat. Hilfen, Versionsaufrufe, unbekannte Optionen, fehlende Werte und Minimalaufrufe sind enthalten. Exit-Code, stdout, stderr und gegebenenfalls die erzeugte Datei sind bytegleich. Bei `merge_kb` ist `--version` bisher eine unbekannte Option (Exit 1). Der MCP-Minimalaufruf öffnet eine komplette Stdio-Sitzung mit Initialize und Initialized. Der interaktive `airust`-Test enthält Pfade mit Unicode-Leerzeichen und unveränderte Ausgaben beim Speichern.

Alle 15 Tests aus `cli` und `mcp_cli` bestanden mit Features `cli,mcp`. Darunter sind fünf Unix-Regressionsprüfungen für native Pfade und ungültige Textargumente. Der MCP-Pfadtest prüft sowohl `--knowledge` als auch `--document`. Der `airust`-Pfadtest speichert und liest denselben Nicht-UTF-8-Namen mit abschließendem Leerzeichen.

## Gegenprobe und Quick

Die Gegenprobe ersetzt in jedem Programm nur die Argumentquelle wieder durch `env::args()`. Vier argv-Regressionstests scheitern, wenigstens einer je Programm. `airust` liest den Nicht-UTF-8-Pfad aus stdin und besteht diesen Test auch in der argv-Gegenprobe. Nach der Rücknahme ist die Quelle bytegleich mit dem Kandidaten, und alle fünf Tests bestehen wieder. `rot.log` enthält den erwarteten Exit 101.

Quick `20261210T235212Z-b18a85bc` ist auf dem sauberen Kandidaten grün. Acht reguläre Bereiche ausgeführt, keine Übernahmen. Default 279 Tests bestanden. All Features 1.110 bestanden, 3 ignoriert. PDF-Backend 16 bestanden. Alle fünf neuen Tests liefen namentlich in All Features. Der separate Laborplan schließt Miri- und Fuzz-Kampagnen während der Tiefenkette aus.
