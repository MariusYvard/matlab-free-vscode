# Couverture scientifique · 0.72.0

[Données compressées](benchmark-signatures-072.json.gz) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273028) · [VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52957273087) · [Signatures](signatures-072.md)

Le corpus historique et les deux grilles complémentaires restent séparés. Les deux moteurs WebAssembly proviennent des VSIX 0.71.0 et 0.72.0. Le moteur natif est celui du VSIX 0.72.0 Windows x64, avec vérification du moteur actif par lots de 128 expressions. Les trois parcours sont comparés aux mêmes fichiers MAT. Les résultats par plateforme ne sont jamais additionnés.

Le [contrôle supplémentaire des six paquets](six-072.md) reproduit ces classements sur les cinq architectures natives et sur WebAssembly.

## Historique

| Unité | Portable 0.71 | Portable 0.72 | Windows x64 0.72 |
|---|---:|---:|---:|
| Essais, expressions | 13 827 | 13 827 | 13 827 |
| Essais, noms | 266 | 266 | 266 |
| Essais, variantes | 13 749 | 13 749 | 13 749 |
| Essais, signatures typées | 1 822 | 1 822 | 1 822 |
| MATLAB accepte, expressions | 11 116 | 11 116 | 11 116 |
| MATLAB accepte, noms | 261 | 261 | 261 |
| MATLAB accepte, variantes | 11 043 | 11 043 | 11 043 |
| MATLAB accepte, signatures typées | 1 540 | 1 540 | 1 540 |
| Moteur exécuté, expressions | 11 116 | 11 116 | 11 116 |
| Moteur exécuté, noms | 261 | 261 | 261 |
| Moteur exécuté, variantes | 11 043 | 11 043 | 11 043 |
| Moteur exécuté, signatures typées | 1 540 | 1 540 | 1 540 |
| Accord, expressions | 11 116 | 11 116 | 11 116 |
| Accord, noms | 261 | 261 | 261 |
| Accord, variantes | 11 043 | 11 043 | 11 043 |
| Accord, signatures typées | 1 540 | 1 540 | 1 540 |
| MATLAB seul | 0 | 0 | 0 |
| Double refus | 2 711 | 2 711 | 2 711 |
| Moteur seul | 0 | 0 | 0 |
| Hors comparaison | 0 | 0 | 0 |
| Dimensions différentes | 0 | 0 | 0 |
| Classe ou nature complexe différente | 0 | 0 | 0 |
| Valeur hors tolérance | 0 | 0 | 0 |
| Éléments comparables en classe et forme | 45 081 | 45 081 | 45 081 |
| Éléments des expressions conformes | 45 081 | 45 081 | 45 081 |
| Accords parmi les expressions retenues par MATLAB | 100,0000 % | 100,0000 % | 100,0000 % |

Face au témoin portable, 0 accords gagnés et 0 perdus. Le classement du portable local diffère de la CI sur 0 lignes et du natif Windows sur 0 lignes. Cette comparaison porte sur les catégories de résultat.

### Lecture par type et forme du premier argument

Chaque expression contribue à une seule ligne par tableau. Les libellés de forme incluent les familles de jeux limites. Par exemple, `bits` désigne les vecteurs consacrés aux opérations bit à bit.

| Type | Essais | MATLAB | Accords 0.71 | Accords 0.72 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| complex | 2 514 | 1 910 | 1 910 | 1 910 | 1 910 | 0 | 0 | 0 |
| complexSingle | 2 514 | 1 910 | 1 910 | 1 910 | 1 910 | 0 | 0 | 0 |
| double | 2 933 | 2 696 | 2 696 | 2 696 | 2 696 | 0 | 0 | 0 |
| logical | 2 933 | 1 904 | 1 904 | 1 904 | 1 904 | 0 | 0 | 0 |
| single | 2 933 | 2 696 | 2 696 | 2 696 | 2 696 | 0 | 0 | 0 |

| Forme ou jeu | Essais | MATLAB | Accords 0.71 | Accords 0.72 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| column | 2 095 | 1 699 | 1 699 | 1 699 | 1 699 | 0 | 0 | 0 |
| empty | 1 257 | 1 047 | 1 047 | 1 047 | 1 047 | 0 | 0 | 0 |
| nd | 2 095 | 1 520 | 1 520 | 1 520 | 1 520 | 0 | 0 | 0 |
| rect | 2 095 | 1 658 | 1 658 | 1 658 | 1 658 | 0 | 0 | 0 |
| row | 2 095 | 1 706 | 1 706 | 1 706 | 1 706 | 0 | 0 | 0 |
| scalar | 2 095 | 1 785 | 1 785 | 1 785 | 1 785 | 0 | 0 | 0 |
| square | 2 095 | 1 701 | 1 701 | 1 701 | 1 701 | 0 | 0 | 0 |

## Extension 0.71

| Unité | Portable 0.71 | Portable 0.72 | Windows x64 0.72 |
|---|---:|---:|---:|
| Essais, expressions | 20 996 | 20 996 | 20 996 |
| Essais, noms | 263 | 263 | 263 |
| Essais, variantes | 20 996 | 20 996 | 20 996 |
| Essais, signatures typées | 2 307 | 2 307 | 2 307 |
| MATLAB accepte, expressions | 11 373 | 11 373 | 11 373 |
| MATLAB accepte, noms | 228 | 228 | 228 |
| MATLAB accepte, variantes | 11 373 | 11 373 | 11 373 |
| MATLAB accepte, signatures typées | 1 390 | 1 390 | 1 390 |
| Moteur exécuté, expressions | 10 643 | 11 373 | 11 373 |
| Moteur exécuté, noms | 218 | 228 | 228 |
| Moteur exécuté, variantes | 10 643 | 11 373 | 11 373 |
| Moteur exécuté, signatures typées | 1 228 | 1 390 | 1 390 |
| Accord, expressions | 10 561 | 11 365 | 11 365 |
| Accord, noms | 218 | 228 | 228 |
| Accord, variantes | 10 561 | 11 365 | 11 365 |
| Accord, signatures typées | 1 228 | 1 390 | 1 390 |
| MATLAB seul | 733 | 0 | 0 |
| Double refus | 9 620 | 9 623 | 9 623 |
| Moteur seul | 3 | 0 | 0 |
| Hors comparaison | 0 | 0 | 0 |
| Dimensions différentes | 1 | 0 | 0 |
| Classe ou nature complexe différente | 48 | 0 | 0 |
| Valeur hors tolérance | 30 | 8 | 8 |
| Éléments comparables en classe et forme | 55 109 | 61 206 | 61 206 |
| Éléments des expressions conformes | 54 996 | 61 151 | 61 151 |
| Accords parmi les expressions retenues par MATLAB | 92,8603 % | 99,9297 % | 99,9297 % |

Face au témoin portable, 804 accords gagnés et 0 perdus. Le classement du portable local diffère de la CI sur 0 lignes et du natif Windows sur 0 lignes. Cette comparaison porte sur les catégories de résultat.

### Lecture par type et forme du premier argument

Chaque expression contribue à une seule ligne par tableau. Les libellés de forme incluent les familles de jeux limites. Par exemple, `bits` désigne les vecteurs consacrés aux opérations bit à bit.

| Type | Essais | MATLAB | Accords 0.71 | Accords 0.72 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| double | 1 114 | 1 016 | 821 | 1 015 | 1 015 | 0 | 0 | 1 |
| int16 | 3 312 | 1 724 | 1 621 | 1 724 | 1 724 | 0 | 0 | 0 |
| int32 | 3 312 | 1 724 | 1 620 | 1 721 | 1 721 | 0 | 0 | 3 |
| int8 | 3 312 | 1 724 | 1 622 | 1 724 | 1 724 | 0 | 0 | 0 |
| single | 10 | 10 | 10 | 10 | 10 | 0 | 0 | 0 |
| uint16 | 3 312 | 1 725 | 1 623 | 1 724 | 1 724 | 0 | 0 | 1 |
| uint32 | 3 312 | 1 725 | 1 621 | 1 722 | 1 722 | 0 | 0 | 3 |
| uint8 | 3 312 | 1 725 | 1 623 | 1 725 | 1 725 | 0 | 0 | 0 |

| Forme ou jeu | Essais | MATLAB | Accords 0.71 | Accords 0.72 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| bits | 2 208 | 1 164 | 1 101 | 1 164 | 1 164 | 0 | 0 | 0 |
| bounds | 2 208 | 1 161 | 1 087 | 1 154 | 1 154 | 0 | 0 | 7 |
| column | 2 208 | 1 176 | 1 104 | 1 176 | 1 176 | 0 | 0 | 0 |
| dependent | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| empty | 2 208 | 1 170 | 1 062 | 1 170 | 1 170 | 0 | 0 | 0 |
| empty3 | 185 | 158 | 0 | 158 | 158 | 0 | 0 | 0 |
| ill | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| large | 179 | 168 | 167 | 168 | 168 | 0 | 0 | 0 |
| nd | 2 208 | 1 062 | 1 008 | 1 062 | 1 062 | 0 | 0 | 0 |
| negative | 185 | 170 | 165 | 169 | 169 | 0 | 0 | 1 |
| nonfinite | 185 | 166 | 136 | 166 | 166 | 0 | 0 | 0 |
| rect | 2 208 | 1 116 | 1 074 | 1 116 | 1 116 | 0 | 0 | 0 |
| row | 2 208 | 1 164 | 1 104 | 1 164 | 1 164 | 0 | 0 | 0 |
| scalar | 2 208 | 1 212 | 1 116 | 1 212 | 1 212 | 0 | 0 | 0 |
| singular | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| small | 185 | 173 | 172 | 173 | 173 | 0 | 0 | 0 |
| square | 2 208 | 1 122 | 1 074 | 1 122 | 1 122 | 0 | 0 | 0 |
| tall | 189 | 175 | 175 | 175 | 175 | 0 | 0 | 0 |
| wide | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |

## Extension 0.72

| Unité | Portable 0.71 | Portable 0.72 | Windows x64 0.72 |
|---|---:|---:|---:|
| Essais, expressions | 12 322 | 12 322 | 12 322 |
| Essais, noms | 207 | 207 | 207 |
| Essais, variantes | 12 212 | 12 212 | 12 212 |
| Essais, signatures typées | 1 093 | 1 093 | 1 093 |
| MATLAB accepte, expressions | 11 188 | 11 188 | 11 188 |
| MATLAB accepte, noms | 197 | 197 | 197 |
| MATLAB accepte, variantes | 11 078 | 11 078 | 11 078 |
| MATLAB accepte, signatures typées | 1 025 | 1 025 | 1 025 |
| Moteur exécuté, expressions | 9 112 | 11 188 | 11 188 |
| Moteur exécuté, noms | 194 | 197 | 197 |
| Moteur exécuté, variantes | 9 002 | 11 078 | 11 078 |
| Moteur exécuté, signatures typées | 953 | 1 025 | 1 025 |
| Accord, expressions | 8 937 | 11 181 | 11 181 |
| Accord, noms | 190 | 197 | 197 |
| Accord, variantes | 8 827 | 11 071 | 11 071 |
| Accord, signatures typées | 945 | 1 025 | 1 025 |
| MATLAB seul | 2 086 | 0 | 0 |
| Double refus | 1 124 | 1 134 | 1 134 |
| Moteur seul | 10 | 0 | 0 |
| Hors comparaison | 0 | 0 | 0 |
| Dimensions différentes | 2 | 0 | 0 |
| Classe ou nature complexe différente | 106 | 0 | 0 |
| Valeur hors tolérance | 57 | 7 | 7 |
| Éléments comparables en classe et forme | 68 804 | 76 904 | 76 904 |
| Éléments des expressions conformes | 68 566 | 76 877 | 76 877 |
| Accords parmi les expressions retenues par MATLAB | 79,8802 % | 99,9374 % | 99,9374 % |

Face au témoin portable, 2 244 accords gagnés et 0 perdus. Le classement du portable local diffère de la CI sur 0 lignes et du natif Windows sur 0 lignes. Cette comparaison porte sur les catégories de résultat.

### Lecture par type et forme du premier argument

Chaque expression contribue à une seule ligne par tableau. Les libellés de forme incluent les familles de jeux limites. Par exemple, `bits` désigne les vecteurs consacrés aux opérations bit à bit.

| Type | Essais | MATLAB | Accords 0.71 | Accords 0.72 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| complex | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| double | 2 720 | 2 468 | 1 600 | 2 464 | 2 464 | 0 | 0 | 4 |
| int16 | 1 147 | 1 042 | 956 | 1 042 | 1 042 | 0 | 0 | 0 |
| int32 | 1 147 | 1 042 | 957 | 1 042 | 1 042 | 0 | 0 | 0 |
| int8 | 1 147 | 1 042 | 956 | 1 042 | 1 042 | 0 | 0 | 0 |
| single | 2 716 | 2 464 | 1 595 | 2 461 | 2 461 | 0 | 0 | 3 |
| uint16 | 1 147 | 1 042 | 956 | 1 042 | 1 042 | 0 | 0 | 0 |
| uint32 | 1 147 | 1 042 | 957 | 1 042 | 1 042 | 0 | 0 | 0 |
| uint8 | 1 147 | 1 042 | 956 | 1 042 | 1 042 | 0 | 0 | 0 |

| Forme ou jeu | Essais | MATLAB | Accords 0.71 | Accords 0.72 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| axes4 | 872 | 770 | 728 | 770 | 770 | 0 | 0 | 0 |
| clipped | 944 | 876 | 804 | 876 | 876 | 0 | 0 | 0 |
| columnPairs | 872 | 812 | 770 | 812 | 812 | 0 | 0 | 0 |
| constant | 872 | 820 | 772 | 820 | 820 | 0 | 0 | 0 |
| dependent | 12 | 12 | 11 | 11 | 11 | 0 | 0 | 1 |
| diag1e-100 | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 0 |
| diag1e-200 | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 0 |
| diag1e100 | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 0 |
| diag1e200 | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 0 |
| ill | 12 | 12 | 10 | 12 | 12 | 0 | 0 | 0 |
| mixed | 872 | 810 | 766 | 810 | 810 | 0 | 0 | 0 |
| nonfiniteCol | 370 | 332 | 272 | 332 | 332 | 0 | 0 | 0 |
| nonfiniteMix | 370 | 328 | 272 | 328 | 328 | 0 | 0 | 0 |
| pages | 872 | 768 | 724 | 768 | 768 | 0 | 0 | 0 |
| poles | 370 | 340 | 330 | 340 | 340 | 0 | 0 | 0 |
| rankOne | 872 | 820 | 772 | 820 | 820 | 0 | 0 | 0 |
| reverse | 944 | 886 | 812 | 884 | 884 | 0 | 0 | 2 |
| row | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |
| rowPages | 872 | 770 | 726 | 770 | 770 | 0 | 0 | 0 |
| signs | 370 | 340 | 330 | 338 | 338 | 0 | 0 | 2 |
| small | 12 | 12 | 10 | 12 | 12 | 0 | 0 | 0 |
| ties | 944 | 878 | 808 | 876 | 876 | 0 | 0 | 2 |
| tiny | 12 | 12 | 12 | 12 | 12 | 0 | 0 | 0 |
| zeroFour | 370 | 318 | 0 | 318 | 318 | 0 | 0 | 0 |
| zeroLead | 370 | 314 | 0 | 314 | 314 | 0 | 0 | 0 |
| zeroMiddle | 370 | 316 | 0 | 316 | 316 | 0 | 0 | 0 |
| zeroTail | 370 | 316 | 0 | 316 | 316 | 0 | 0 | 0 |
| zeroTwice | 370 | 318 | 0 | 318 | 318 | 0 | 0 | 0 |

## Suivi des 815 écarts de la 0.71

Le point de départ est [la grille archivée](../docs/benchmark-signatures-071.json.gz). Le témoin portable 0.71 est également rejoué avec les références de cette version pour isoler les changements de référence. Une acceptation supplémentaire est résolue ici lorsque les deux moteurs rejettent de nouveau la même entrée. Ce rapprochement ne certifie pas les messages d’erreur.

| Motif 0.71 | Ancien total | Résolus par le témoin | Résolus en portable | Résolus en natif |
|---|---:|---:|---:|---:|
| extraAcceptance | 3 | 0 | 3 | 3 |
| shape | 1 | 0 | 1 | 1 |
| type | 48 | 0 | 48 | 48 |
| unsupported | 733 | 0 | 733 | 733 |
| value | 30 | 0 | 22 | 22 |
| Total | 815 | 0 | 807 | 807 |

### Écarts subsistants

| N° | Expression | Portable | Windows |
|---|---:|---:|---:|
| 12 654 | `hilbert(uint16([-Inf -257 -1 0 1 255 256 Inf NaN]))` | value | value |
| 15 966 | `hilbert(int32([-Inf -257 -1 0 1 255 256 Inf NaN]))` | value | value |
| 16 118 | `xcorr(int32([-Inf -257 -1 0 1 255 256 Inf NaN]),int32(3))` | value | value |
| 16 119 | `xcorr(int32([-Inf -257 -1 0 1 255 256 Inf NaN]),2)` | value | value |
| 19 278 | `hilbert(uint32([-Inf -257 -1 0 1 255 256 Inf NaN]))` | value | value |
| 19 430 | `xcorr(uint32([-Inf -257 -1 0 1 255 256 Inf NaN]),uint32(3))` | value | value |
| 19 431 | `xcorr(uint32([-Inf -257 -1 0 1 255 256 Inf NaN]),2)` | value | value |
| 20 035 | `roots([-3 -2 -1 0 1])` | value | value |

### Diagnostic numérique

Les neuf lignes ci-dessous ont fait l’objet d’un second calcul. Le classement officiel conserve le seuil par composante et la position des éléments. Les diagnostics ne changent aucun score.
L’écart global relatif divise le maximum des modules des différences par le maximum des modules MATLAB. Pour les quatre racines, les 24 permutations sont vérifiées sans changer les matrices comparées.
Pour les autocorrélations, les produits et les sommes sont calculés en entiers de précision arbitraire puis soustraits aux valeurs binaires sans arrondi intermédiaire. Pour Hilbert, seule la partie réelle est comparée aux échantillons saturés. Les deux dernières colonnes donnent les erreurs absolues maximales de ces comparaisons.
À la ligne 16118, le maximum de |r(k) − r(−k)| vaut 455,111 dans MATLAB et 0 dans le moteur évalué. La somme exacte est symétrique.
À la ligne 19430, le maximum de |r(k) − r(−k)| vaut 252,853 dans MATLAB et 0 dans le moteur évalué. La somme exacte est symétrique.
À la ligne 20035, les racines prises dans l’ordre 3, 1, 2, 4 respectent les seuils historiques. Le plus grand module du polynôme évalué en ces racines vaut 8,75677e-15.

| N° | Fonction | Décision portable | Écart global relatif | Écart après permutation | Écart MATLAB au calcul exact | Écart portable au calcul exact |
|---|---:|---:|---:|---:|---:|---:|
| 9 342 | hilbert | match | 2,64802e-16 | — | 2,41585e-12 | 0 |
| 12 654 | hilbert | value | 2,23414e-16 | — | 3,24007e-12 | 0 |
| 15 966 | hilbert | value | 1,7727e-16 | — | 2,6491e-07 | 0 |
| 16 118 | xcorr | value | 3,33067e-16 | — | 2053 | 1019 |
| 16 119 | xcorr | value | 3,33067e-16 | — | 2053 | 1019 |
| 19 278 | hilbert | value | 2,27461e-16 | — | 2,11928e-07 | 0 |
| 19 430 | xcorr | value | 2,84331e-17 | — | 524,498 | 509 |
| 19 431 | xcorr | value | 2,84331e-17 | — | 524,498 | 509 |
| 20 035 | roots | value | 1,94289 | 1,04738e-15 | — | — |

## Évolution de la grille 072

Le [premier passage MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52954538902) comportait 42 écarts. Parmi eux, 35 sont résolus dans le moteur portable et 35 dans le moteur Windows. Les deux acceptations supplémentaires initiales sont résolues en cas de double refus. Les références du premier passage et de la révision livrée ont été collectées indépendamment.

| N° | Expression | Premier passage | Portable | Windows |
|---|---:|---:|---:|---:|
| 487 | `tiedrank(int8(reshape(1:12,1,3,4)))` | value | match | match |
| 1 634 | `tiedrank(uint8(reshape(1:12,1,3,4)))` | value | match | match |
| 2 781 | `tiedrank(int16(reshape(1:12,1,3,4)))` | value | match | match |
| 3 928 | `tiedrank(uint16(reshape(1:12,1,3,4)))` | value | match | match |
| 5 075 | `tiedrank(int32(reshape(1:12,1,3,4)))` | value | match | match |
| 6 222 | `tiedrank(uint32(reshape(1:12,1,3,4)))` | value | match | match |
| 6 984 | `compan(double([0 3 3 5 5 9]))` | unsupported | match | match |
| 6 985 | `roots(double([0 3 3 5 5 9]))` | value | value | value |
| 7 094 | `roots(double([9;5;5;3;3;0]))` | value | value | value |
| 7 321 | `tiedrank(double(reshape(1:12,1,3,4)))` | value | match | match |
| 8 011 | `compan(single([0 3 3 5 5 9]))` | unsupported | match | match |
| 8 012 | `roots(single([0 3 3 5 5 9]))` | value | value | value |
| 8 121 | `roots(single([9;5;5;3;3;0]))` | value | value | value |
| 8 348 | `tiedrank(single(reshape(1:12,1,3,4)))` | value | match | match |
| 9 046 | `range(zeros(0,3,2,'single'))` | shape | match | match |
| 9 078 | `hilbert(zeros(0,3,2,'single'))` | extraAcceptance | bothRejected | bothRejected |
| 9 083 | `peak2peak(zeros(0,3,2,'single'))` | shape | match | match |
| 9 231 | `range(zeros(0,3,2,'double'))` | shape | match | match |
| 9 263 | `hilbert(zeros(0,3,2,'double'))` | extraAcceptance | bothRejected | bothRejected |
| 9 268 | `peak2peak(zeros(0,3,2,'double'))` | shape | match | match |
| 9 838 | `poly(zeros(1,3,0,2,'single'))` | unsupported | match | match |
| 10 023 | `poly(zeros(1,3,0,2,'double'))` | unsupported | match | match |
| 10 156 | `range(zeros(0,0,2,'single'))` | shape | match | match |
| 10 174 | `find(zeros(0,0,2,'single'))` | shape | match | match |
| 10 193 | `peak2peak(zeros(0,0,2,'single'))` | shape | match | match |
| 10 197 | `det(zeros(0,0,2,'single'))` | unsupported | match | match |
| 10 341 | `range(zeros(0,0,2,'double'))` | shape | match | match |
| 10 359 | `find(zeros(0,0,2,'double'))` | shape | match | match |
| 10 378 | `peak2peak(zeros(0,0,2,'double'))` | shape | match | match |
| 10 382 | `det(zeros(0,0,2,'double'))` | unsupported | match | match |
| 10 953 | `compan(single([0;NaN;Inf;-Inf]))` | unsupported | match | match |
| 11 113 | `hilbert(single([NaN 1;2 Inf;3 -Inf]))` | value | match | match |
| 11 319 | `roots(single([-5 -1 0 1 5]))` | value | value | value |
| 11 508 | `compan(single([0 -1 -2 -3 -4]))` | unsupported | match | match |
| 11 528 | `pinv(single([1e-14 1e-10 1e-6]))` | value | match | match |
| 11 546 | `pinv(single([1 0;0 1e-7;0 0]))` | value | match | match |
| 11 548 | `rank(single([1 0;0 1e-7;0 0]))` | value | match | match |
| 11 717 | `compan(double([0;NaN;Inf;-Inf]))` | unsupported | match | match |
| 11 877 | `hilbert(double([NaN 1;2 Inf;3 -Inf]))` | value | match | match |
| 12 083 | `roots(double([-5 -1 0 1 5]))` | value | value | value |
| 12 272 | `compan(double([0 -1 -2 -3 -4]))` | unsupported | match | match |
| 12 307 | `cond(double([1 2;2 4;4 8]))` | value | value | value |

### Position des racines et singularité

Chaque appel de `roots` conserve sa décision par position. Le contrôle complémentaire énumère les permutations et retient celle qui minimise le plus grand écart absolu. La dernière colonne réapplique les seuils par composante après permutation.

| N° | Ordre retenu | Écart maximal | Seuils respectés après permutation |
|---|---:|---:|---:|
| 6 985 | 3, 4, 1, 2 | 4,91517e-15 | Oui |
| 7 094 | 1, 4, 5, 2, 3 | 2,53656e-15 | Oui |
| 8 012 | 3, 4, 1, 2 | 7,46844e-07 | Oui |
| 8 121 | 1, 4, 5, 2, 3 | 2,54631e-07 | Oui |
| 11 319 | 4, 1, 2, 3 | 5,99806e-07 | Oui |
| 12 083 | 4, 1, 2, 3 | 1,77636e-15 | Oui |

À la ligne 12307, la seconde colonne de `[1 2;2 4;4 8]` est exactement le double de la première. Le conditionnement mathématique est infini. La décomposition numérique de MATLAB donne 2.307408182562973e+16, le moteur portable donne inf et le moteur Windows donne inf. Le comparateur conserve les sorties numériques observées.

## Écarts sur les entrées retenues par MATLAB

La grille complémentaire explore les entiers de 8 à 32 bits, les masques de bits, les valeurs non finies, les tableaux vides à trois dimensions, les grandes amplitudes et les défauts de rang. Les erreurs des entrées invalides restent séparées. La fréquence ci-dessous reflète la construction du corpus, sans pondération par l’usage réel.

| Grille | Nom | Refus | Dimensions | Type | Valeurs | Total |
|---|---:|---:|---:|---:|---:|---:|
| Extension 0.72 | roots | 0 | 0 | 0 | 6 | 6 |
| Extension 0.71 | xcorr | 0 | 0 | 0 | 4 | 4 |
| Extension 0.71 | hilbert | 0 | 0 | 0 | 3 | 3 |
| Extension 0.71 | roots | 0 | 0 | 0 | 1 | 1 |
| Extension 0.72 | cond | 0 | 0 | 0 | 1 | 1 |

## Lecture des résultats

Le [comparateur](../test/parity/compare_sweep066.py) vérifie la forme, puis la classe et le caractère réel ou complexe avant les valeurs. Les sorties simples utilisent 3 × 10⁻⁶ en relatif et 3 × 10⁻⁷ en absolu. Les doubles utilisent 2 × 10⁻¹¹ et 2 × 10⁻¹². Les classes entières et logiques exigent l’égalité exacte. Les NaN doivent occuper les mêmes positions. Un élément complexe compte pour une valeur, même si les deux composantes sont contrôlées. Les tableaux vides apportent des preuves de forme et de type, sans ajouter de valeur.

Une ligne hors comparaison correspond à une sortie que la sonde MATLAB écarte, par exemple un type non numérique. Les doubles refus ne valident ni la cause, ni les messages. Les avertissements MATLAB sont désactivés pendant cette collecte. La comparaison ne qualifie ni l’intégralité d’un nom, ni les bibliothèques, ni les projets Simulink et Simscape.

## Windows x64 par lots de 128 expressions

Le worker du VSIX reçoit `clear;` séparément de `guard066=0;` au début de chaque lot. La voie native est contrôlée au démarrage et à la fin de chaque lot. Ce protocole ne constitue pas un test de session continue.

## Vérification indépendante de svd

Le workflow MATLAB contrôle le premier vecteur par assertion et conserve les deux autres sorties dans `nonfinite072.mat`. Le moteur portable et le worker Windows exécutent les trois expressions hors grille. Le contrôle compare les dimensions, le type et les valeurs, y compris les emplacements des NaN. Les colonnes sont parcourues successivement. Ces résultats ne sont pas ajoutés aux totaux des grilles.

| Expression | Type MATLAB | Forme | Valeurs MATLAB | Portable | Windows |
|---|---:|---:|---:|---:|---:|
| `svd([NaN 0;0 1])` | float64 | 2 × 1 | nan, nan | Conforme | Conforme |
| `svd(single([Inf 0 0;0 1 0]))` | float32 | 2 × 1 | nan, nan | Conforme | Conforme |
| `svd([NaN 0;0 1],'matrix')` | float64 | 2 × 2 | nan, 0.0, 0.0, nan | Conforme | Conforme |
