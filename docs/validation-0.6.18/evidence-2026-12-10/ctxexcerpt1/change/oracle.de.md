# Reihenfolge im Ausschnitt auf 66b6c95

In excerpt läuft die äußere Schleife über die Bytepositionen der ursprünglichen Zeichen und ermittelt Wortgrenzen. An jeder Wortgrenze prüft any die Suchterme in der Reihenfolge des BTreeSet. Der erste passende Wortanfang beendet die äußere Schleife. Auch ein lexikografisch späterer Term gewinnt daher, wenn sein Wort früher im Text steht.

Der Orakeltest verwendet den früheren Treffer über und den späteren Treffer alpha, jeweils weit genug voneinander entfernt. Die Suchanfragen variieren Eingabereihenfolge und Unicode-Schreibweise. Aus dem bekannten Präfix und dem Budget von 21 Bytes folgen die festen UTF-8-Grenzen 33 und 53.
