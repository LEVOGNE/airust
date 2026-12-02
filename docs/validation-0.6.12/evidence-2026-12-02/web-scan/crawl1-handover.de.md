# CRAWL1

Zweig opt/CRAWL1, fbcd79fb8137ba148c1c3988751d7738f8083776 auf 3c56989. In links_follow stammen gespeicherter Text und Links aus derselben bereits geparsten Antwort. Unterhalb der Tiefengrenze entfällt der zweite Abruf. Pro Seite übernimmt der Crawler die ersten 100 passenden Links in der bisherigen Reihenfolge, einschließlich Duplikaten und bereits besuchter URLs. Erst dann filtert die Warteschlange besuchte URLs. LIFO bleibt erhalten. Der öffentliche Seitentyp sowie die produktive Prüfung jeder angeforderten URL, der DNS-Antwort und der Verbindungsadressen sind unverändert.

Der Routentest nutzt eine auf die Test-Task begrenzte HTML-Antwort nach der URL-Prüfung. Bei einem zweiten Abruf der Startseite ändert sich ihr Inhalt. Auf der Basis wurde nur die cfg(test)-Naht mit identischem Test eingesetzt. Die Basis scheitert mit /, /, /changed. Der Kandidat ruft /, /second, /first ab. Der Test prüft Anzahl, Reihenfolge, URL, Titel, Text und SHA-256 aller drei gespeicherten Zeilen. Die 98 mehrfach vorkommenden, bereits besuchten Links verbrauchen ihren Platz vor der Auswahl der Folgeziele. Ein Fremdhost, der 101. passende Link und Links jenseits der Tiefengrenze bleiben außen vor. Die beiden bestehenden Prüfungen zur Netzwerk- und Scheme-Regel bestanden. Es wurde kein externes Netz benutzt.

Der Vorlauf mit gemeinsamem Cargo-Zielordner ist verworfen. Beleg für den Gesamtlauf sind der neu übersetzte Kandidat und der namentlich bestandene Crawler-Test im Zielordner dieses Zweigs.

Kandidatenlauf 20261202T214655Z-8fe42f4f auf dem angegebenen Commit.

```text
EXECUTED  fmt/default                      passed           0.7s (quick suite)
EXECUTED  clippy-default/default           passed           6.9s (quick suite)
EXECUTED  clippy-all/default               passed          27.0s (quick suite)
EXECUTED  test-default/default             passed          51.6s tests={'passed': 271, 'failed': 0, 'ignored': 0} (quick suite)
EXECUTED  test-all/default                 passed         305.8s tests={'passed': 1016, 'failed': 0, 'ignored': 3} (quick suite)
EXECUTED  contracts/default                passed           0.7s (quick suite)
EXECUTED  controller/default               passed          12.7s (quick suite)
EXECUTED  pdf-backend/default              passed          28.0s tests={'passed': 14, 'failed': 0, 'ignored': 0} (quick suite)
RESULT    passed
```
