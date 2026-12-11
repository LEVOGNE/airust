# STATEFILE1

`opt/STATEFILE1`, Commit `530b9db8d7cd24822969753302e352fa0db5730d` auf `dc08cec`.

`read_record` öffnet `server.json` einmal. Größe und Dateityp werden am geöffneten Handle geprüft. Der Leser nimmt höchstens 4.097 Bytes entgegen und lehnt mehr als 4.096 vor der JSON-Dekodierung mit `Invalid server state file` ab. Der Pfadtypcheck erhält die bisherige Ablehnung von Symlinks und statischen Sonderdateien. Bei einer nicht zu öffnenden, schon als zu groß erkannten Datei bleibt die frühere Zustandsmeldung erhalten.

## Orakel

Zwei getrennte Archive mit derselben Laborinstrumentierung vergleichen stdout, stderr und Exit-Code für fehlende, leere, gültige und ungültige Dateien, 4.096 und 4.097 Byte und ein Verzeichnis. Geprüft werden Vordergrundstart, Hintergrundstart, Stopp und die tatsächliche Bereitschaftsprüfung mit einem inerten Datensatz. Der Stopp verwendet seine bisherigen Nutzermeldungen. Die Start- und Bereitschaftsproben melden erfolgreiche Prüfgrenzen mit Laborausgaben. Die Instrumentierung hält vor Serverstart, Prozesssignal und Portbindung an. Die Patches liegen als `oracle-A.diff` und `oracle-B.diff` bei.

## Deterministischer Grenztest

Der Test liest einen gültigen Datensatz von genau 4.096 Byte und öffnet anschließend ein Handle auf dieselbe Datei. Nach dessen Größenkontrolle hängt er einen Byte Leerraum an. Der JSON-Datensatz bleibt gültig, die Dateigröße beträgt nun 4.097 Byte. Der Lesehelfer muss den gleichen Zustandsfehler wie bei einer von Anfang an zu großen Datei liefern. Die Rotprobe entfernt nur die Kontrolle der tatsächlich gelesenen Länge im Archiv, während das Lesevolumen auf 4.097 Byte begrenzt bleibt.

Alle 28 Orakelvergleiche sind bytegleich. Die Rotprobe scheiterte mit Exit 101 wie erwartet. Nach Rücknahme ist die Quelle bytegleich mit dem Kandidaten und der Test grün.

## Quick

`20261211T013100Z-70a7870b` auf `530b9db8d7cd24822969753302e352fa0db5730d`: alle acht Bereiche grün, 279 Standardtests und 1120 Tests mit allen Features, dort 3 ignoriert. Miri und eigenständige Fuzz-Läufe sind während der Tiefenkette ausgesetzt.
