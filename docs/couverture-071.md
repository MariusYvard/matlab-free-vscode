# Couverture scientifique · 0.71.0

[Données compressées](benchmark-signatures-071.json.gz) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) · [VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387695) · [Signatures](signatures-071.md)

Le corpus historique et la grille complémentaire restent séparés. Les deux moteurs WebAssembly proviennent des VSIX 0.70.0 et 0.71.0. Le moteur natif est celui du VSIX 0.71.0 Windows x64, avec vérification du moteur actif par lots de 128 expressions. Les trois parcours sont comparés aux mêmes fichiers MAT. Les résultats par plateforme ne sont jamais additionnés.

## Historique

| Unité | Portable 0.70 | Portable 0.71 | Windows x64 0.71 |
|---|---:|---:|---:|
| Essais, expressions | 13 827 | 13 827 | 13 827 |
| Essais, noms | 266 | 266 | 266 |
| Essais, variantes | 13 749 | 13 749 | 13 749 |
| Essais, signatures typées | 1 822 | 1 822 | 1 822 |
| MATLAB accepte, expressions | 11 116 | 11 116 | 11 116 |
| MATLAB accepte, noms | 261 | 261 | 261 |
| MATLAB accepte, variantes | 11 043 | 11 043 | 11 043 |
| MATLAB accepte, signatures typées | 1 540 | 1 540 | 1 540 |
| Moteur exécuté, expressions | 11 114 | 11 116 | 11 116 |
| Moteur exécuté, noms | 261 | 261 | 261 |
| Moteur exécuté, variantes | 11 041 | 11 043 | 11 043 |
| Moteur exécuté, signatures typées | 1 540 | 1 540 | 1 540 |
| Accord, expressions | 11 102 | 11 116 | 11 116 |
| Accord, noms | 261 | 261 | 261 |
| Accord, variantes | 11 029 | 11 043 | 11 043 |
| Accord, signatures typées | 1 540 | 1 540 | 1 540 |
| MATLAB seul | 2 | 0 | 0 |
| Double refus | 2 711 | 2 711 | 2 711 |
| Moteur seul | 0 | 0 | 0 |
| Hors comparaison | 0 | 0 | 0 |
| Dimensions différentes | 0 | 0 | 0 |
| Classe ou nature complexe différente | 8 | 0 | 0 |
| Valeur hors tolérance | 4 | 0 | 0 |
| Éléments comparables en classe et forme | 45 017 | 45 081 | 45 081 |
| Éléments des expressions conformes | 44 981 | 45 081 | 45 081 |
| Accords parmi les expressions retenues par MATLAB | 99,8741 % | 100,0000 % | 100,0000 % |

Face au témoin portable, 14 accords gagnés et 0 perdus. Le classement du portable local diffère de la CI sur 0 lignes et du natif Windows sur 0 lignes. Cette comparaison porte sur les catégories de résultat.

### Lecture par type et forme du premier argument

Chaque expression contribue à une seule ligne par tableau. Les libellés de forme incluent les familles de jeux limites. Par exemple, `bits` désigne les vecteurs consacrés aux opérations bit à bit.

| Type | Essais | MATLAB | Accords 0.70 | Accords 0.71 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| complex | 2 514 | 1 910 | 1 906 | 1 910 | 1 910 | 0 | 0 | 0 |
| complexSingle | 2 514 | 1 910 | 1 905 | 1 910 | 1 910 | 0 | 0 | 0 |
| double | 2 933 | 2 696 | 2 696 | 2 696 | 2 696 | 0 | 0 | 0 |
| logical | 2 933 | 1 904 | 1 902 | 1 904 | 1 904 | 0 | 0 | 0 |
| single | 2 933 | 2 696 | 2 693 | 2 696 | 2 696 | 0 | 0 | 0 |

| Forme ou jeu | Essais | MATLAB | Accords 0.70 | Accords 0.71 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| column | 2 095 | 1 699 | 1 698 | 1 699 | 1 699 | 0 | 0 | 0 |
| empty | 1 257 | 1 047 | 1 047 | 1 047 | 1 047 | 0 | 0 | 0 |
| nd | 2 095 | 1 520 | 1 516 | 1 520 | 1 520 | 0 | 0 | 0 |
| rect | 2 095 | 1 658 | 1 654 | 1 658 | 1 658 | 0 | 0 | 0 |
| row | 2 095 | 1 706 | 1 705 | 1 706 | 1 706 | 0 | 0 | 0 |
| scalar | 2 095 | 1 785 | 1 785 | 1 785 | 1 785 | 0 | 0 | 0 |
| square | 2 095 | 1 701 | 1 697 | 1 701 | 1 701 | 0 | 0 | 0 |

## Extension

| Unité | Portable 0.70 | Portable 0.71 | Windows x64 0.71 |
|---|---:|---:|---:|
| Essais, expressions | 20 996 | 20 996 | 20 996 |
| Essais, noms | 263 | 263 | 263 |
| Essais, variantes | 20 996 | 20 996 | 20 996 |
| Essais, signatures typées | 2 307 | 2 307 | 2 307 |
| MATLAB accepte, expressions | 11 373 | 11 373 | 11 373 |
| MATLAB accepte, noms | 228 | 228 | 228 |
| MATLAB accepte, variantes | 11 373 | 11 373 | 11 373 |
| MATLAB accepte, signatures typées | 1 390 | 1 390 | 1 390 |
| Moteur exécuté, expressions | 4 030 | 10 643 | 10 643 |
| Moteur exécuté, noms | 187 | 218 | 218 |
| Moteur exécuté, variantes | 4 030 | 10 643 | 10 643 |
| Moteur exécuté, signatures typées | 532 | 1 228 | 1 228 |
| Accord, expressions | 3 995 | 10 561 | 10 561 |
| Accord, noms | 187 | 218 | 218 |
| Accord, variantes | 3 995 | 10 561 | 10 561 |
| Accord, signatures typées | 532 | 1 228 | 1 228 |
| MATLAB seul | 7 346 | 733 | 733 |
| Double refus | 9 620 | 9 620 | 9 620 |
| Moteur seul | 3 | 3 | 3 |
| Hors comparaison | 0 | 0 | 0 |
| Dimensions différentes | 1 | 1 | 1 |
| Classe ou nature complexe différente | 18 | 48 | 48 |
| Valeur hors tolérance | 13 | 30 | 30 |
| Éléments comparables en classe et forme | 15 076 | 55 109 | 55 109 |
| Éléments des expressions conformes | 15 032 | 54 996 | 54 996 |
| Accords parmi les expressions retenues par MATLAB | 35,1271 % | 92,8603 % | 92,8603 % |

Face au témoin portable, 6 566 accords gagnés et 0 perdus. Le classement du portable local diffère de la CI sur 0 lignes et du natif Windows sur 0 lignes. Cette comparaison porte sur les catégories de résultat.

### Lecture par type et forme du premier argument

Chaque expression contribue à une seule ligne par tableau. Les libellés de forme incluent les familles de jeux limites. Par exemple, `bits` désigne les vecteurs consacrés aux opérations bit à bit.

| Type | Essais | MATLAB | Accords 0.70 | Accords 0.71 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| double | 1 114 | 1 016 | 817 | 821 | 821 | 1 | 18 | 13 |
| int16 | 3 312 | 1 724 | 529 | 1 621 | 1 621 | 0 | 5 | 3 |
| int32 | 3 312 | 1 724 | 529 | 1 620 | 1 620 | 0 | 5 | 4 |
| int8 | 3 312 | 1 724 | 529 | 1 622 | 1 622 | 0 | 5 | 2 |
| single | 10 | 10 | 4 | 10 | 10 | 0 | 0 | 0 |
| uint16 | 3 312 | 1 725 | 529 | 1 623 | 1 623 | 0 | 5 | 2 |
| uint32 | 3 312 | 1 725 | 529 | 1 621 | 1 621 | 0 | 5 | 4 |
| uint8 | 3 312 | 1 725 | 529 | 1 623 | 1 623 | 0 | 5 | 2 |

| Forme ou jeu | Essais | MATLAB | Accords 0.70 | Accords 0.71 | Accords Windows | Écarts de forme | Écarts de type | Écarts de valeur |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| bits | 2 208 | 1 164 | 354 | 1 101 | 1 101 | 0 | 0 | 3 |
| bounds | 2 208 | 1 161 | 354 | 1 087 | 1 087 | 0 | 0 | 14 |
| column | 2 208 | 1 176 | 354 | 1 104 | 1 104 | 0 | 0 | 0 |
| dependent | 4 | 4 | 0 | 4 | 4 | 0 | 0 | 0 |
| empty | 2 208 | 1 170 | 354 | 1 062 | 1 062 | 0 | 12 | 0 |
| empty3 | 185 | 158 | 0 | 0 | 0 | 0 | 0 | 0 |
| ill | 4 | 4 | 2 | 4 | 4 | 0 | 0 | 0 |
| large | 179 | 168 | 167 | 167 | 167 | 0 | 1 | 0 |
| nd | 2 208 | 1 062 | 342 | 1 008 | 1 008 | 0 | 6 | 0 |
| negative | 185 | 170 | 165 | 165 | 165 | 0 | 0 | 3 |
| nonfinite | 185 | 166 | 136 | 136 | 136 | 1 | 17 | 9 |
| rect | 2 208 | 1 116 | 354 | 1 074 | 1 074 | 0 | 6 | 0 |
| row | 2 208 | 1 164 | 354 | 1 104 | 1 104 | 0 | 0 | 0 |
| scalar | 2 208 | 1 212 | 354 | 1 116 | 1 116 | 0 | 0 | 0 |
| singular | 4 | 4 | 0 | 4 | 4 | 0 | 0 | 0 |
| small | 185 | 173 | 172 | 172 | 172 | 0 | 0 | 1 |
| square | 2 208 | 1 122 | 354 | 1 074 | 1 074 | 0 | 6 | 0 |
| tall | 189 | 175 | 175 | 175 | 175 | 0 | 0 | 0 |
| wide | 4 | 4 | 4 | 4 | 4 | 0 | 0 | 0 |

## Les quatorze divergences signalées en 0.70

La première colonne de résultats restitue le classement de la publication locale précédente. Les trois suivantes utilisent la nouvelle référence MATLAB. Les résidus peuvent varier entre machines et entre compilations. Le [détail numérique](calcul-071.md) documente séparément le rejeu des fichiers originaux.

| N° | Fonction | 0.70 archivée | 0.70 rejouée | 0.71 portable | 0.71 Windows |
|---|---:|---:|---:|---:|---:|
| 4 753 | detrend | value | value | match | match |
| 4 812 | mldivide | value | value | match | match |
| 5 172 | detrend | value | value | match | match |
| 6 429 | detrend | type | type | match | match |
| 6 848 | detrend | type | type | match | match |
| 7 326 | mldivide | type | type | match | match |
| 8 286 | raylcdf | type | type | match | match |
| 9 838 | mrdivide | unsupported | unsupported | match | match |
| 9 840 | mldivide | unsupported | unsupported | match | match |
| 12 714 | detrend | type | type | match | match |
| 13 133 | detrend | type | type | match | match |
| 13 192 | mldivide | value | value | match | match |
| 13 552 | detrend | type | type | match | match |
| 13 733 | raylcdf | type | type | match | match |

## Essais intermédiaires de la 0.71

Chaque ligne reprend les décisions du moteur WebAssembly construit pendant le workflow de référence. Les essais intermédiaires sont conservés pour suivre les corrections. Leurs résultats ne remplacent pas le contrôle des paquets définitifs.

| Référence | Révision | Historique conforme | Extension conforme | Refus moteur* | Formes* | Types* | Valeurs* | Moteur seul* | Double refus* |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [52932389371](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932389371) | 0a762a8 | 11 114 | 6 321 | 4 912 | 1 | 126 | 13 | 273 | 9 350 |
| [52932867301](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932867301) | f74754a | 11 114 | 6 321 | 4 912 | 1 | 126 | 13 | 273 | 9 350 |
| [52933748577](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52933748577) | d452cd3 | 11 114 | 7 023 | 4 210 | 1 | 126 | 13 | 273 | 9 350 |
| [52935015167](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52935015167) | f069d1f | 11 116 | 10 465 | 829 | 1 | 48 | 30 | 15 | 9 608 |
| [52941387729](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) | 4051674 | 11 116 | 10 561 | 733 | 1 | 48 | 30 | 3 | 9 620 |

Les colonnes marquées d’un astérisque concernent exclusivement la grille complémentaire.

## Variabilité des références MATLAB

Chaque archive originale est vérifiée par SHA-256 avant la lecture de ses fichiers MAT. Les résultats des 14 cas sont conservés dans le champ `referenceVariations` du corpus compressé et dans `variations-071.json` dans l’archive des sondes. Le tableau compare les sorties de MATLAB lui-même à celles du run 52809439042. Chaque cellule précise la nature réelle ou complexe et le plus grand écart absolu de composante. Le comptage final recense les différences exactes de classe, forme ou valeurs, sans utiliser les tolérances des accords.

| Run MATLAB | 4753 | 5172 | 12714 | 13133 | 13552 | Différences / 14 |
|---|---:|---:|---:|---:|---:|---:|
| [52748711862](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52748711862) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52762358189](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52762358189) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52797905499](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52797905499) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52799686710](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52799686710) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52809439042](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439042) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52932389371](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932389371) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52932867301](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932867301) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52933748577](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52933748577) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52935015167](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52935015167) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |
| [52941387729](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | Réel · 0 | 0 |

Les sorties des quatorze expressions sont identiques dans les archives MAT contrôlées. Les cas 4753 et 5172 portent sur des tableaux réels single. Les entrées de 12714, 13133 et 13552 sont complexes single. Un faible résidu imaginaire non nul suffit à changer la nature du résultat. La classe et la nature complexe restent contrôlées avant les tolérances sur les valeurs. Les campagnes chronométrées, qui ne conservent pas nécessairement les sorties MAT, sont distinctes de cette série. Ces mesures n’isolent pas une cause matérielle.

### Contrôle après chronométrage de la première révision

Sur la révision intermédiaire `f069d1f`, un [contrôle supplémentaire](https://github.com/MariusYvard/matlab-free-vscode/blob/f069d1fb90add3f8ce5f7cfee192f75b1f097d04/test/expressions070/measure070.m) compare les deux dernières affectations MATLAB à la référence MAT. Le fichier `repeat.csv` du [premier passage](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52937418462) sur AMD EPYC 7763 contient 11 116 succès. Celui du [second passage](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52937421755) sur Intel Xeon 6975P-C contient 11 111 succès et cinq zéros. Le rapprochement avec `cases.json` et `checks.json` identifie les lignes 4753, 5172, 12714, 13133 et 13552 de `detrend` en simple précision. Leur état `referenceDrift` indique un écart de MATLAB à sa propre référence. Le CSV ne donne ni l’amplitude, ni les composantes responsables. Les cinq lignes sont exclues du classement de ce second passage. Les accords avec les fichiers MAT restent comptés dans la grille historique. Les processeurs, les environnements et les sessions diffèrent, ce qui empêche d’attribuer cet écart au seul processeur.

### Deux passages sur la révision livrée

Les [premier](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943597654) et [second](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52943606430) passages ont tous deux relevé un AMD EPYC 9V74. Les 11 116 références sont restées stables dans les deux sessions. Les 11 116 réponses finales de chacun des deux workers ont concordé à chaque passage. La variation de cinq références detrend sur Intel lors de la première candidate demeure une limite de reproductibilité. Les deux nouveaux passages sur AMD ne la lèvent pas.

### Deux régressions intermédiaires sur les vecteurs complexes

Les vecteurs ligne et colonne single portent les numéros 11876 et 12295. Ces lignes distinctes des 14 cas initiaux étaient déjà conformes en 0.70. Les colonnes de décision ci-dessous reprennent les résultats WASM des workflows et les comparent à leurs propres références MATLAB, avec les tolérances historiques inchangées.

| Run | Révision | MATLAB imag. 11876 | WASM 11876 | MATLAB imag. 12295 | WASM 12295 |
|---|---:|---:|---:|---:|---:|
| [52809439042](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52809439042) | 5900de8 | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | match | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | match |
| [52932389371](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932389371) | 0a762a8 | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | type | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | type |
| [52932867301](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52932867301) | f74754a | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | type | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | type |
| [52933748577](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52933748577) | d452cd3 | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | type | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | type |
| [52935015167](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52935015167) | f069d1f | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | match | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | match |
| [52941387729](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52941387729) | 4051674 | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | match | 1.490116e-07 · 8.940697e-08 · 5.960464e-08 | match |

Les sorties MATLAB des deux vecteurs sont identiques dans les archives ci-dessus. La différence de classe observée lors des premiers essais provient donc du moteur testé.

Sur les paquets livrés, les décisions portables des lignes 11876 et 12295 sont respectivement match et match. Les décisions du worker Windows sont match et match.

## Écarts sur les entrées retenues par MATLAB

La grille complémentaire explore les entiers de 8 à 32 bits, les masques de bits, les valeurs non finies, les tableaux vides à trois dimensions, les grandes amplitudes et les défauts de rang. Les erreurs des entrées invalides restent séparées. La fréquence ci-dessous reflète la construction du corpus, sans pondération par l’usage réel.

| Grille | Nom | Refus | Dimensions | Type | Valeurs | Total |
|---|---:|---:|---:|---:|---:|---:|
| Extension | poisspdf | 60 | 0 | 0 | 0 | 60 |
| Extension | harmmean | 56 | 0 | 0 | 0 | 56 |
| Extension | cumtrapz | 55 | 0 | 0 | 0 | 55 |
| Extension | iqr | 55 | 0 | 0 | 0 | 55 |
| Extension | unwrap | 55 | 0 | 0 | 0 | 55 |
| Extension | poisscdf | 54 | 0 | 0 | 0 | 54 |
| Extension | nchoosek | 48 | 0 | 0 | 0 | 48 |
| Extension | compan | 30 | 0 | 1 | 0 | 31 |
| Extension | poly | 24 | 1 | 0 | 0 | 25 |
| Extension | tiedrank | 1 | 0 | 24 | 0 | 25 |
| Extension | pdist2 | 24 | 0 | 0 | 0 | 24 |
| Extension | trace | 18 | 0 | 0 | 0 | 18 |
| Extension | trapz | 1 | 0 | 6 | 9 | 16 |
| Extension | roots | 13 | 0 | 0 | 1 | 14 |
| Extension | mldivide | 12 | 0 | 0 | 0 | 12 |
| Extension | mpower | 12 | 0 | 0 | 0 | 12 |
| Extension | polyarea | 12 | 0 | 0 | 0 | 12 |
| Extension | raylcdf | 12 | 0 | 0 | 0 | 12 |
| Extension | raylpdf | 12 | 0 | 0 | 0 | 12 |
| Extension | tpdf | 12 | 0 | 0 | 0 | 12 |
| Extension | zscore | 7 | 0 | 1 | 0 | 8 |
| Extension | cov | 6 | 0 | 1 | 0 | 7 |
| Extension | hilbert | 1 | 0 | 0 | 5 | 6 |
| Extension | xcorr | 0 | 0 | 0 | 4 | 4 |
| Extension | gamma | 2 | 0 | 0 | 1 | 3 |
| Extension | log1p | 1 | 0 | 0 | 2 | 3 |
| Extension | log2 | 1 | 0 | 0 | 2 | 3 |
| Extension | cos | 1 | 0 | 1 | 0 | 2 |
| Extension | cot | 1 | 0 | 1 | 0 | 2 |
| Extension | cotd | 1 | 0 | 1 | 0 | 2 |
| Extension | csc | 1 | 0 | 1 | 0 | 2 |
| Extension | cscd | 1 | 0 | 1 | 0 | 2 |
| Extension | exp | 1 | 0 | 1 | 0 | 2 |
| Extension | log | 1 | 0 | 0 | 1 | 2 |
| Extension | log10 | 1 | 0 | 0 | 1 | 2 |
| Extension | peak2peak | 1 | 0 | 0 | 1 | 2 |
| Extension | pinv | 1 | 0 | 0 | 1 | 2 |
| Extension | prod | 1 | 0 | 1 | 0 | 2 |
| Extension | rssq | 1 | 0 | 0 | 1 | 2 |
| Extension | sec | 1 | 0 | 1 | 0 | 2 |
| Extension | secd | 1 | 0 | 1 | 0 | 2 |
| Extension | sin | 1 | 0 | 1 | 0 | 2 |
| Extension | sinc | 1 | 0 | 1 | 0 | 2 |
| Extension | tan | 1 | 0 | 1 | 0 | 2 |
| Extension | vander | 1 | 0 | 1 | 0 | 2 |
| Extension | abs | 1 | 0 | 0 | 0 | 1 |
| Extension | acos | 1 | 0 | 0 | 0 | 1 |
| Extension | acosd | 1 | 0 | 0 | 0 | 1 |
| Extension | acosh | 1 | 0 | 0 | 0 | 1 |
| Extension | acot | 1 | 0 | 0 | 0 | 1 |
| Extension | acotd | 1 | 0 | 0 | 0 | 1 |
| Extension | acoth | 1 | 0 | 0 | 0 | 1 |
| Extension | acsc | 1 | 0 | 0 | 0 | 1 |
| Extension | acscd | 1 | 0 | 0 | 0 | 1 |
| Extension | acsch | 1 | 0 | 0 | 0 | 1 |
| Extension | all | 1 | 0 | 0 | 0 | 1 |
| Extension | angle | 1 | 0 | 0 | 0 | 1 |
| Extension | any | 1 | 0 | 0 | 0 | 1 |
| Extension | asec | 1 | 0 | 0 | 0 | 1 |
| Extension | asecd | 1 | 0 | 0 | 0 | 1 |
| Extension | asech | 1 | 0 | 0 | 0 | 1 |
| Extension | asin | 1 | 0 | 0 | 0 | 1 |
| Extension | asind | 1 | 0 | 0 | 0 | 1 |
| Extension | asinh | 1 | 0 | 0 | 0 | 1 |
| Extension | atan | 1 | 0 | 0 | 0 | 1 |
| Extension | atand | 1 | 0 | 0 | 0 | 1 |
| Extension | atanh | 1 | 0 | 0 | 0 | 1 |
| Extension | ceil | 1 | 0 | 0 | 0 | 1 |
| Extension | cond | 1 | 0 | 0 | 0 | 1 |
| Extension | conj | 1 | 0 | 0 | 0 | 1 |
| Extension | corr | 0 | 0 | 1 | 0 | 1 |
| Extension | corrcoef | 0 | 0 | 1 | 0 | 1 |
| Extension | cosd | 1 | 0 | 0 | 0 | 1 |
| Extension | cosh | 1 | 0 | 0 | 0 | 1 |
| Extension | coth | 1 | 0 | 0 | 0 | 1 |
| Extension | csch | 1 | 0 | 0 | 0 | 1 |
| Extension | cummax | 1 | 0 | 0 | 0 | 1 |
| Extension | cummin | 1 | 0 | 0 | 0 | 1 |
| Extension | cumprod | 1 | 0 | 0 | 0 | 1 |
| Extension | cumsum | 1 | 0 | 0 | 0 | 1 |
| Extension | dct | 1 | 0 | 0 | 0 | 1 |
| Extension | deg2rad | 1 | 0 | 0 | 0 | 1 |
| Extension | detrend | 1 | 0 | 0 | 0 | 1 |
| Extension | diff | 1 | 0 | 0 | 0 | 1 |
| Extension | double | 1 | 0 | 0 | 0 | 1 |
| Extension | eps | 1 | 0 | 0 | 0 | 1 |
| Extension | erf | 1 | 0 | 0 | 0 | 1 |
| Extension | erfc | 1 | 0 | 0 | 0 | 1 |
| Extension | erfcinv | 1 | 0 | 0 | 0 | 1 |
| Extension | erfcx | 1 | 0 | 0 | 0 | 1 |
| Extension | erfinv | 1 | 0 | 0 | 0 | 1 |
| Extension | expm1 | 1 | 0 | 0 | 0 | 1 |
| Extension | factorial | 1 | 0 | 0 | 0 | 1 |
| Extension | fft | 1 | 0 | 0 | 0 | 1 |
| Extension | fft2 | 1 | 0 | 0 | 0 | 1 |
| Extension | fftshift | 1 | 0 | 0 | 0 | 1 |
| Extension | find | 1 | 0 | 0 | 0 | 1 |
| Extension | fix | 1 | 0 | 0 | 0 | 1 |
| Extension | flip | 1 | 0 | 0 | 0 | 1 |
| Extension | fliplr | 1 | 0 | 0 | 0 | 1 |
| Extension | flipud | 1 | 0 | 0 | 0 | 1 |
| Extension | floor | 1 | 0 | 0 | 0 | 1 |
| Extension | gammaln | 1 | 0 | 0 | 0 | 1 |
| Extension | geomean | 1 | 0 | 0 | 0 | 1 |
| Extension | hankel | 1 | 0 | 0 | 0 | 1 |
| Extension | idct | 1 | 0 | 0 | 0 | 1 |
| Extension | ifft | 1 | 0 | 0 | 0 | 1 |
| Extension | ifft2 | 1 | 0 | 0 | 0 | 1 |
| Extension | ifftshift | 1 | 0 | 0 | 0 | 1 |
| Extension | imag | 1 | 0 | 0 | 0 | 1 |
| Extension | int16 | 1 | 0 | 0 | 0 | 1 |
| Extension | int32 | 1 | 0 | 0 | 0 | 1 |
| Extension | int8 | 1 | 0 | 0 | 0 | 1 |
| Extension | iscolumn | 1 | 0 | 0 | 0 | 1 |
| Extension | isdiag | 1 | 0 | 0 | 0 | 1 |
| Extension | isempty | 1 | 0 | 0 | 0 | 1 |
| Extension | isfinite | 1 | 0 | 0 | 0 | 1 |
| Extension | isfloat | 1 | 0 | 0 | 0 | 1 |
| Extension | ishermitian | 1 | 0 | 0 | 0 | 1 |
| Extension | isinf | 1 | 0 | 0 | 0 | 1 |
| Extension | isinteger | 1 | 0 | 0 | 0 | 1 |
| Extension | islogical | 1 | 0 | 0 | 0 | 1 |
| Extension | ismatrix | 1 | 0 | 0 | 0 | 1 |
| Extension | ismissing | 1 | 0 | 0 | 0 | 1 |
| Extension | isnan | 1 | 0 | 0 | 0 | 1 |
| Extension | isnumeric | 1 | 0 | 0 | 0 | 1 |
| Extension | isreal | 1 | 0 | 0 | 0 | 1 |
| Extension | isrow | 1 | 0 | 0 | 0 | 1 |
| Extension | isscalar | 1 | 0 | 0 | 0 | 1 |
| Extension | issparse | 1 | 0 | 0 | 0 | 1 |
| Extension | issymmetric | 1 | 0 | 0 | 0 | 1 |
| Extension | isvector | 1 | 0 | 0 | 0 | 1 |
| Extension | kurtosis | 1 | 0 | 0 | 0 | 1 |
| Extension | length | 1 | 0 | 0 | 0 | 1 |
| Extension | logical | 1 | 0 | 0 | 0 | 1 |
| Extension | max | 1 | 0 | 0 | 0 | 1 |
| Extension | mean | 1 | 0 | 0 | 0 | 1 |
| Extension | median | 1 | 0 | 0 | 0 | 1 |
| Extension | min | 1 | 0 | 0 | 0 | 1 |
| Extension | ndims | 1 | 0 | 0 | 0 | 1 |
| Extension | nextpow2 | 1 | 0 | 0 | 0 | 1 |
| Extension | nnz | 1 | 0 | 0 | 0 | 1 |
| Extension | nonzeros | 1 | 0 | 0 | 0 | 1 |
| Extension | norm | 0 | 0 | 0 | 1 | 1 |
| Extension | normcdf | 1 | 0 | 0 | 0 | 1 |
| Extension | norminv | 1 | 0 | 0 | 0 | 1 |
| Extension | normpdf | 1 | 0 | 0 | 0 | 1 |
| Extension | not | 1 | 0 | 0 | 0 | 1 |
| Extension | numel | 1 | 0 | 0 | 0 | 1 |
| Extension | psi | 1 | 0 | 0 | 0 | 1 |
| Extension | rad2deg | 1 | 0 | 0 | 0 | 1 |
| Extension | range | 1 | 0 | 0 | 0 | 1 |
| Extension | real | 1 | 0 | 0 | 0 | 1 |
| Extension | rms | 1 | 0 | 0 | 0 | 1 |
| Extension | rot90 | 1 | 0 | 0 | 0 | 1 |
| Extension | round | 1 | 0 | 0 | 0 | 1 |
| Extension | sech | 1 | 0 | 0 | 0 | 1 |
| Extension | sign | 1 | 0 | 0 | 0 | 1 |
| Extension | sind | 1 | 0 | 0 | 0 | 1 |
| Extension | single | 1 | 0 | 0 | 0 | 1 |
| Extension | sinh | 1 | 0 | 0 | 0 | 1 |
| Extension | size | 1 | 0 | 0 | 0 | 1 |
| Extension | skewness | 1 | 0 | 0 | 0 | 1 |
| Extension | sort | 1 | 0 | 0 | 0 | 1 |
| Extension | sqrt | 1 | 0 | 0 | 0 | 1 |
| Extension | squeeze | 1 | 0 | 0 | 0 | 1 |
| Extension | std | 1 | 0 | 0 | 0 | 1 |
| Extension | sum | 1 | 0 | 0 | 0 | 1 |
| Extension | svd | 1 | 0 | 0 | 0 | 1 |
| Extension | tand | 1 | 0 | 0 | 0 | 1 |
| Extension | tanh | 1 | 0 | 0 | 0 | 1 |
| Extension | uint16 | 1 | 0 | 0 | 0 | 1 |
| Extension | uint32 | 1 | 0 | 0 | 0 | 1 |
| Extension | uint8 | 1 | 0 | 0 | 0 | 1 |
| Extension | uminus | 1 | 0 | 0 | 0 | 1 |
| Extension | unique | 1 | 0 | 0 | 0 | 1 |
| Extension | uplus | 1 | 0 | 0 | 0 | 1 |
| Extension | var | 1 | 0 | 0 | 0 | 1 |
| Extension | vecnorm | 1 | 0 | 0 | 0 | 1 |

## Lecture des résultats

Le [comparateur](../test/parity/compare_sweep066.py) vérifie la forme, puis la classe et le caractère réel ou complexe avant les valeurs. Les sorties simples utilisent 3 × 10⁻⁶ en relatif et 3 × 10⁻⁷ en absolu. Les doubles utilisent 2 × 10⁻¹¹ et 2 × 10⁻¹². Les classes entières et logiques exigent l’égalité exacte. Les NaN doivent occuper les mêmes positions. Un élément complexe compte pour une valeur, même si les deux composantes sont contrôlées. Les tableaux vides apportent des preuves de forme et de type, sans ajouter de valeur.

Une ligne hors comparaison correspond à une sortie que la sonde MATLAB écarte, par exemple un type non numérique. Les doubles refus ne valident ni la cause, ni les messages. Les avertissements MATLAB sont désactivés pendant cette collecte. La comparaison ne qualifie ni l’intégralité d’un nom, ni les bibliothèques, ni les projets Simulink et Simscape.

## Windows x64 en session continue

Les résultats natifs ci-dessus viennent de lots de 128 expressions. Le worker du VSIX reçoit `clear;` séparément de `guard066=0;` au début de chaque lot. Le premier appel réinitialise aussi le [journal de session](../extension/src/SessionPolicy.ts). Le contrôle du moteur au démarrage et à la fin de chaque lot confirme la voie native.

### Première révision · f069d1f

Le premier essai sur la grille complémentaire regroupait ces commandes dans `clear; guard066=0;`. Le journal a alors conservé les opérations des lots précédents. Le contrôle de fin de lot a détecté le repli en WASM à la ligne 2 176. Une seconde exécution de ce scénario, avec contrôle du moteur après chaque expression, situe le changement à la ligne **2 053**. À cet instant, le journal contient 1 024 commandes validées, dont 17 initialisations. Le worker signale « Limite du journal de session atteinte ». Un nouvel appel isolé à `clear;` ne réactive pas la voie native dans cette session. Ces contrôles utilisent le worker réel via [le pilote Node](../test/perf/worker.cjs), sans interface VS Code.

Avant la ligne 2 053, la session contient quatre tableaux logiques 2 × 3 × 2 et un scalaire double. La présence de tenseurs oriente vers le [sérialiseur d’objets de la première révision](https://github.com/MariusYvard/matlab-free-vscode/blob/f069d1fb90add3f8ce5f7cfee192f75b1f097d04/core/src/checkpoint/objects.rs). Aucun de ces tableaux ne positionne son indicateur `object`. Le point de reprise renvoie un octet nul et le worker rejoue le journal en WASM. Le refus se reproduit avec un unique tableau 3D logique ou double.

Les 48 valeurs des quatre tableaux sont conservées exactement au changement de moteur. Sur 2 176 expressions tentées, la comparaison avec les lots natifs couvre 1 049 sorties et 5 222 éléments. Seules deux sorties diffèrent en valeur, avec des écarts maximaux de 2,78 × 10⁻¹⁷ sur `chi2pdf` (2 174) et 5,55 × 10⁻¹⁷ sur `chi2cdf` (2 176), dans les tolérances.

### Révision livrée · 4051674

Le même scénario à commandes groupées a été rejoué, avec contrôle du moteur après chaque expression. La voie native reste active pendant les 2 176 expressions. Dix expressions supplémentaires aboutissent avant la ligne 2 053. Le seuil des 1 024 commandes validées est donc atteint plus tôt, avant la ligne 2 040. Le [point de reprise](../core/src/checkpoint.rs) renvoie alors `MFVS0004`. Avant la ligne 2 053, après 1 034 opérations au total, il renvoie `MFVS0004`. Les 48 éléments des quatre tableaux logiques restent identiques après l’exécution de cette ligne. Le moteur observé après un dernier `clear;` isolé est `native`.

La comparaison avec les lots natifs couvre 1 059 sorties et 5 256 éléments. Toutes les sorties sont identiques. L’archive `session-071.zip` contient les scripts, les sorties MAT et les audits des deux révisions. Le sous-dossier `r1` conserve le constat initial et sa reproduction. Ces contrôles ne couvrent pas les autres types ni toutes les durées de session.

| Variable de contrôle | Première révision | Révision livrée |
|---|---:|---:|
| `true(2)` | MATLAB 5 | MATLAB 5 |
| `reshape(1:12,2,3,2)` | refused | MFVS0004 |
| `reshape(1:12,2,3,2)>2` | refused | MFVS0004 |
| `single(reshape(1:12,2,3,2))` | MFVS0004 | MFVS0004 |
| `reshape(1:12,2,3,2)>2; b=int8(2)` | MFVS0004 | MFVS0004 |
