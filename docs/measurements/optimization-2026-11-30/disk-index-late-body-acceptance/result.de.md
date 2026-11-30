# OPT-10 · Abnahmemessung

Ergebnis: Negativergebnis. Regel: `9020ae86da1c2f9dddd8031a33c7f4b43d6a0a1a491a51735ec480b0861a3f8f`.

Die Zellen mit verfehlter A2-Kontrolle sind keine. Die verfehlten B-Kostengrenzen sind {'100000-64/rarenone': ['M', 'T'], '100000-64/commonnone': ['M', 'T'], '100000-800/rarenone': ['M', 'T'], '1000000-64/rarenone': ['M', 'T']}.

F ist der erste Suchaufruf auf der geöffneten Verbindung. M und T betreffen den warmen Betrieb. Ein Faktor über 1 bedeutet höhere Latenz.

| Zelle | M A2/A | T A2/A | F A2/A | M B/A | T B/A | F B/A | schnellere B-Runden | Gewinn |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 100000-64/common | 1.0091 | 1.0092 | – | 0.8218 | 0.8203 | – | 6/6 | ja |
| 100000-64/rare | 0.9888 | 0.9844 | – | 0.9596 | 0.9508 | – | 5/6 | ja |
| 100000-64/singleton | 0.9939 | 1.0014 | 1.0657 | 0.9910 | 1.0038 | 1.0684 | 27/45 | nein |
| 100000-64/mixed | 1.0200 | 1.0237 | – | 0.8330 | 0.8305 | – | 6/6 | ja |
| 100000-64/absent | 0.9996 | 1.0035 | 0.9198 | 0.9663 | 0.9671 | 1.0374 | 38/45 | nein |
| 100000-64/scoped | 0.9693 | 0.9636 | – | 0.7855 | 0.7783 | – | 6/6 | ja |
| 100000-64/scan99 | 1.0117 | 1.0204 | – | 0.8409 | 0.8463 | – | 6/6 | ja |
| 100000-64/scan100 | 0.9717 | 0.9684 | – | 0.7844 | 0.7880 | – | 6/6 | ja |
| 100000-64/scan101 | 1.0015 | 1.0082 | – | 0.8107 | 0.8116 | – | 6/6 | ja |
| 100000-64/rarenone | 0.9923 | 0.9920 | – | 1.5308 | 1.4978 | – | 0/6 | nein |
| 100000-64/commonnone | 0.9796 | 0.9746 | – | 1.1573 | 1.1521 | – | 0/6 | nein |
| 100000-800/common | 1.0276 | 1.0244 | – | 0.5408 | 0.5397 | – | 6/6 | ja |
| 100000-800/rare | 0.9950 | 0.9965 | – | 0.9530 | 0.8450 | – | 6/6 | ja |
| 100000-800/singleton | 0.9920 | 0.9905 | 1.0220 | 0.9878 | 0.9899 | 1.0399 | 25/45 | nein |
| 100000-800/mixed | 0.9840 | 0.9825 | – | 0.5129 | 0.5079 | – | 6/6 | ja |
| 100000-800/absent | 1.0006 | 1.0093 | 0.9589 | 0.9868 | 0.9948 | 0.9915 | 29/45 | nein |
| 100000-800/scoped | 1.0266 | 0.9891 | – | 0.5253 | 0.5122 | – | 6/6 | ja |
| 100000-800/scan99 | 0.9924 | 0.9947 | – | 0.5030 | 0.5083 | – | 6/6 | ja |
| 100000-800/scan100 | 1.0094 | 1.0105 | – | 0.5163 | 0.5160 | – | 6/6 | ja |
| 100000-800/scan101 | 0.9916 | 0.9766 | – | 0.5155 | 0.5119 | – | 6/6 | ja |
| 100000-800/rarenone | 0.9994 | 1.0015 | – | 1.3502 | 1.2547 | – | 0/6 | nein |
| 100000-800/commonnone | 0.9588 | 0.9626 | – | 0.8211 | 0.8189 | – | 6/6 | ja |
| 1000000-64/common | 0.9964 | 0.9932 | – | 0.8273 | 0.8228 | – | 6/6 | ja |
| 1000000-64/rare | 0.9955 | 0.9935 | – | 0.9585 | 0.9432 | – | 6/6 | ja |
| 1000000-64/singleton | 0.9872 | 0.9915 | 1.0478 | 1.0064 | 1.0052 | 1.0432 | 19/45 | nein |
| 1000000-64/mixed | 1.0240 | 1.0124 | – | 0.8331 | 0.8292 | – | 6/6 | ja |
| 1000000-64/absent | 1.0047 | 1.0121 | 0.9843 | 0.9864 | 0.9883 | 1.0164 | 35/45 | nein |
| 1000000-64/scoped | 0.9907 | 0.9945 | – | 0.8461 | 0.8288 | – | 6/6 | ja |
| 1000000-64/scan99 | 1.0044 | 0.9893 | – | 0.8228 | 0.8058 | – | 6/6 | ja |
| 1000000-64/scan100 | 0.9802 | 0.9600 | – | 0.8138 | 0.7989 | – | 6/6 | ja |
| 1000000-64/scan101 | 1.0008 | 0.9932 | – | 0.8311 | 0.8284 | – | 6/6 | ja |
| 1000000-64/rarenone | 0.9990 | 1.0026 | – | 1.5456 | 1.5061 | – | 0/6 | nein |
| 1000000-64/commonnone | 0.9927 | 0.9887 | – | 0.8579 | 0.8706 | – | 6/6 | ja |
| 1000000-800/common | 0.9647 | 0.9839 | – | 0.5107 | 0.5174 | – | 6/6 | ja |
| 1000000-800/rare | 1.0121 | 1.0102 | – | 0.7023 | 0.7135 | – | 6/6 | ja |
| 1000000-800/singleton | 0.9984 | 0.9955 | 1.0071 | 1.0028 | 1.0010 | 1.0496 | 17/45 | nein |
| 1000000-800/mixed | 1.0358 | 1.0170 | – | 0.5412 | 0.5336 | – | 6/6 | ja |
| 1000000-800/absent | 1.0197 | 1.0235 | 0.9689 | 0.9960 | 1.0008 | 1.0135 | 29/45 | nein |
| 1000000-800/scoped | 1.0019 | 0.9951 | – | 0.5328 | 0.5155 | – | 6/6 | ja |
| 1000000-800/scan99 | 0.9766 | 0.9922 | – | 0.5191 | 0.5250 | – | 6/6 | ja |
| 1000000-800/scan100 | 0.9975 | 0.9925 | – | 0.5203 | 0.5249 | – | 6/6 | ja |
| 1000000-800/scan101 | 1.0118 | 1.0084 | – | 0.5392 | 0.5396 | – | 6/6 | ja |
| 1000000-800/rarenone | 0.9668 | 0.9647 | – | 1.0859 | 1.0755 | – | 0/6 | nein |
| 1000000-800/commonnone | 0.9657 | 1.0062 | – | 0.5604 | 0.5674 | – | 6/6 | ja |

## Jede langsamere Zelle

| Zelle | höhere A2-Werte gegenüber A | höhere B-Werte gegenüber A |
|---|---|---|
| 100000-64/common | M, T, pooled_median | – |
| 100000-64/singleton | T, pooled_p95, first | T, pooled_p95, first |
| 100000-64/mixed | M, T, pooled_median, pooled_p95 | – |
| 100000-64/absent | T | first |
| 100000-64/scan99 | M, T, pooled_p95 | – |
| 100000-64/scan101 | M, T, pooled_p95 | – |
| 100000-64/rarenone | – | M, T, pooled_median, pooled_p95 |
| 100000-64/commonnone | – | M, T, pooled_median, pooled_p95 |
| 100000-800/common | M, T, pooled_median, pooled_p95 | – |
| 100000-800/singleton | first | first |
| 100000-800/absent | M, T | – |
| 100000-800/scoped | M, pooled_median | – |
| 100000-800/scan100 | M, T, pooled_median, pooled_p95 | – |
| 100000-800/rarenone | T | M, T, pooled_median, pooled_p95 |
| 1000000-64/singleton | pooled_p95, first | M, T, pooled_median, pooled_p95, first |
| 1000000-64/mixed | M, T, pooled_median, pooled_p95 | – |
| 1000000-64/absent | M, T, pooled_median, pooled_p95 | first |
| 1000000-64/scoped | pooled_median, pooled_p95 | – |
| 1000000-64/scan99 | M, pooled_median | – |
| 1000000-64/scan101 | M | – |
| 1000000-64/rarenone | T, pooled_median | M, T, pooled_median, pooled_p95 |
| 1000000-64/commonnone | pooled_p95 | – |
| 1000000-800/common | pooled_p95 | – |
| 1000000-800/rare | M, T | – |
| 1000000-800/singleton | first | M, T, pooled_median, pooled_p95, first |
| 1000000-800/mixed | M, T, pooled_median, pooled_p95 | – |
| 1000000-800/absent | M, T, pooled_median, pooled_p95 | T, first |
| 1000000-800/scoped | M | – |
| 1000000-800/scan101 | M, T, pooled_median, pooled_p95 | – |
| 1000000-800/rarenone | – | M, T, pooled_median, pooled_p95 |
| 1000000-800/commonnone | T, pooled_median, pooled_p95 | – |

Die absoluten M-, T- und F-Werte in Nanosekunden, die jeweiligen Prozesswerte, gepoolten Kennzahlen, Last, I/O-Summen, Mediane und p95 in Bytes sowie alle I/O-Erhöhungen stehen in `summary.json`. Die Rohproben liegen in `results/`.
