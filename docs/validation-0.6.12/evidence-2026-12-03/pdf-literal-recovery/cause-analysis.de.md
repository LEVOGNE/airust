# PDF-Fuzzbefund auf 66f45d1

Die langsame Einheit enthält eine Seite. Der Korpusbeleg hat SHA-256 a3fab03157a98248fa53d30cdf448a999c364c00eacb573a1e2bd027bc254bf9. Im vorliegenden Fuzzprotokoll steht „slow-unit“. Ein Crash oder Timeout ist für diese Einheit nicht belegt.

## Zuordnung der drei Protokolllücken

Die erste begrenzte Zählung ruft den Inhaltsparser mit leerem Operatorhandler auf. Von den ersten 32.000 gezählten Schleifenbesuchen entfallen 15.848 auf content/parser.rs:3081 und 15.060 auf lexer.rs:247. Bis dahin wurden 35 Operatoren geliefert. Weder Layout noch Zeichenausgabe laufen in diesem Vergleich.

Für die vollständige Zuordnung wurde im Labor je unverändertem Inhaltsstrom das Ergebnis erfolgloser Literal-Scans vorab bestimmt. Die Tabelle berücksichtigt Verschachtelung und die jeweils geltende Escape-Behandlung. Die Diagnose überspringt diese erfolglosen Durchläufe und summiert ihre modellierte Iterationszahl bis zum nächsten im Originaltrace sichtbaren Decoderereignis. Erfolgreiche Scans und übrige Arbeit sind in dieser Zahl nicht enthalten. Die Phasen stammen aus den jeweiligen Aufrufpfaden. Das Modell liefert 57 UTF-8-Bytes wie im Releaseprotokoll. Ein Gleichheitsvergleich allein anhand der Länge wäre kein Textorakel.

| Abschnitt des Originaltraces | Modellierte Iterationen der zwei erfolglosen Scans |
|---|---:|
| Erstes langes Intervall im Span-Durchlauf | 35.382.320 |
| Zweites langes Intervall im Span-Durchlauf | 10.026.474 |
| Letzte Decoderwarnung bis XY-cut | 48.583.533 |

Im dritten Intervall liegen 739.850 Iterationen am Ende des Span-Durchlaufs und 47.843.683 im zweiten Durchlauf für Einzelzeichen. Der anschließende Pfadparser meldet dafür null. Die XY-cut-Breitenprüfung kehrt vor der Allokation des Dichtevektors zurück. Die Tabelle ordnet Arbeit zu, nicht jeden einzelnen CPU-Zyklus. Stoppuhrwerte stammen aus dem vorhandenen Trace.

## Schranke und Korrekturstelle

Ein einzelner Literal-Scan endet spätestens am Ende seines Eingabebereichs. Die vorhandenen Grenzen für erfolgreiche Operatoren und aufeinanderfolgende Fehler begrenzen nicht die Summe der Zeichenprüfungen in Wiederholungsversuchen. Eine für diesen Weg wirksame kumulative Seitenschranke fehlt. Der Eingabebestand und die Breitenwarnung belegen keine unendliche Schleife.

Kleinster Schutzvorschlag: ein gemeinsames Arbeitsbudget der Literal-Scanner pro extrahierter Seite, auch über die Einzelzeichenextraktion und den allgemeinen Lexer hinweg. Bei Überschreitung muss der Backendfehler bis zum Aufrufer gelangen, ohne Teiltext oder Eintrag im Ergebnis-Cache. Der öffentliche Ladeweg kann anschließend seinen bestehenden PDF-Fehlerweg nutzen. src/pdf_loader.rs prüft das Textlimit erst nach extract_text. Ein engeres Datei-, Ausgabe- oder XY-cut-Limit ist keine gezielte Korrektur. Das Produktionsbudget muss auch gültige, textreiche Seiten und Form-XObjects berücksichtigen. Keine API- oder Releaseänderung im Labor.

## Deterministischer Regressionsvertrag

Die kopierte 0.3.5-Laborfassung zählt die drei tatsächlichen Literal-Scan-Schleifen, einschließlich des schnellen linearen Vorlaufs. Das Beispielbudget max(65.536, 8 × dekodierte Hauptstromlänge) ist nur eine Testgrenze. Bei Erschöpfung stoppt das Labor vor dem nächsten Schleifenrumpf über ein eigens abgefangenes Diagnosesignal. Im Produkt ist ein regulärer Fehler erforderlich. Der gespeicherte Test prüft den Typ des Diagnosesignals sowie den exakten Zählerstand. Eine Uhr spielt dabei keine Rolle.

Bei identischen Dateigrößen (11.391 B), Seitenzahlen (1) und dekodierten Inhaltsstromlängen (16.384 B) braucht das harmlose Kontrolldokument 32 gezählte Besuche. Die gesicherte Fuzz-Einheit erreicht den Stopp nach 131.072 Besuchen. Die separate harmlose Koordinatenkontrolle halbiert die Textpositionen auf beiden Seiten von sentences.pdf: Seite 1 liefert in beiden Fällen 79 Besuche im Parser ohne Operatorhandler und fünf Operatoren. Die fertigen Texte beider Seiten stimmen byteweise überein.

Die acht Seiten von blank, sentences, count-subtrees-correct, forms-depth-10 und data/pdf/sample wurden im unveränderten Backend als UTF-8-Bytes gesichert und mit den Ausgaben der Laborfassung verglichen. Alle acht sind bytegleich. Dasselbe gilt für die drei Seiten der zwei konstruierten Kontrollen. Das ist keine Abnahme eines Produktionslimits für das große historische Dokumentenkorpus.

Rohbelege: parser-zaehlung.txt (begrenzte Direktzählung), phasen-modell-voll.txt (vollständige Modellzählung), schranke.tsv (direkter Regressionstest), referenz/ und referenz-budget/ (Bytevergleich), test/ (Laborzähler und Test), corpus/ (Original). Entwicklung und Prüfung fanden in der Laborkopie statt.
