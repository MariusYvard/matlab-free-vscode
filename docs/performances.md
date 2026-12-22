# Performances de MATLAB Free

## Version 0.56.0 · Windows x64 et portable

[Quatre campagnes appariées](performances-056.md) · [Rapport interactif](performances-056.html) · [Séries brutes](benchmark-056.json) · [Protocole des workers](workers-056.md)

Les scripts identiques, les données variables et les commandes de VS Code sont mesurés séparément. La comparaison directe avec MATLAB sur Linux reste celle de la version précédente.

## Version 0.55.0 · MATLAB R2025b Update 7 · Linux x64

[Référence MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157355) · [Données brutes, section matlab](benchmark-055.json) · [Paires 0.54 et 0.55](performances-055.md) · [Rapport hors ligne](performances-055.html)

Sur AMD EPYC 7763, les contrôles du banc portent sur 149 800 valeurs. Les nombres indiquent combien des 16 scénarios sont plus rapides que MATLAB sur chaque campagne. La 0.54 a tourné sur un autre hôte, AMD EPYC 9V45. Pour évaluer une régression entre versions, consulter les mesures alternées sur un même hôte.

| Configuration | Médiane 0.54 | Médiane 0.55 | P95 0.54 | P95 0.55 |
|---|---:|---:|---:|---:|
| Rust seul | 16 | 16 | 16 | 16 |
| Sélection automatique | 15 | 14 | 12 | 11 |
| Worker natif | 15 | 13 | 12 | 12 |
| Worker WebAssembly | 14 | 14 | 9 | 8 |

En médiane le worker natif reste derrière MATLAB sur les produits vectoriels, la puissance matricielle et la SVD fixe. La sélection automatique passe devant sur la puissance. Le portable reste derrière sur les produits vectoriels et la FFT fixe. La mesure exclut le lancement complet de VS Code et les vues graphiques. Les scénarios répétés à l’identique peuvent profiter des caches.

## Version 0.54.0 · MATLAB R2025b Update 7 · Linux x64

[Exécution](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50826687320) · [Données](benchmark-0.54.0.json) · [Six éditions](performances-054.md) · [Rapport hors ligne](performances-054.html)

Sur AMD EPYC 9V45, 149 800 valeurs de contrôle. Nombre de scénarios plus rapides que MATLAB sur les 16 mesurés. Les deux campagnes ne partagent pas nécessairement la même machine. Une variation du nombre de scénarios n’est donc pas une mesure appariée de gain de vitesse.

| Configuration | Médiane 0.53 | Médiane 0.54 | P95 0.53 | P95 0.54 |
|---|---:|---:|---:|---:|
| Rust seul | 16 | 16 | 16 | 16 |
| Sélection automatique | 15 | 15 | 11 | 12 |
| Worker natif | 15 | 15 | 11 | 12 |
| Worker WebAssembly | 14 | 14 | 9 | 9 |

Mesures hors activation complète et rendu de VS Code. Pour identifier les régressions, utiliser les séries alternées des VSIX présentées dans le [bilan détaillé](performances-054.md).

## Version 0.53.0 · MATLAB R2025b Update 7 · Linux x64

[Exécution](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50812786040) · [Données Linux](benchmark-0.53.0.json) · [Comparaisons entre versions](performances-053.md) · [Rapport hors ligne](performances-053.html)

Nombre de scénarios sur 16 avec un temps inférieur à MATLAB. Les mesures comparatives se font dans chaque campagne sur la même machine. Le changement de processeur entre campagnes (AMD EPYC 9V74 puis 9V45) empêche d’attribuer l’évolution des scores à la seule version du moteur. Les gains entre versions se mesurent séparément sur les mêmes hôtes. Les temps chauds excluent l’ouverture de VS Code et le rendu. Les entrées inchangées peuvent solliciter les caches.

| Mode | 0.52 médiane | 0.52 P95 | 0.53 médiane | 0.53 P95 |
|---|---:|---:|---:|---:|
| Rust seul | 16 | 16 | 16 | 16 |
| Automatique | 14 | 11 | 15 | 11 |
| Worker natif | 14 | 11 | 15 | 11 |
| Worker WebAssembly | 14 | 8 | 14 | 9 |

## Version 0.52.0 · MATLAB R2025b Update 7 · Linux x64

[Exécution](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50804642274) · [Données Linux](benchmark-0.52.0.json) · [Comparaisons entre versions](performances-052.md)

Le banc du commit 578217d porte sur 16 scénarios et 149 800 valeurs. Il mesure les temps chauds sur AMD EPYC 9V74, hors éditeur et rendu. Les scripts fixes peuvent profiter des caches. Nombre de durées inférieures à MATLAB, médiane puis P95. Le processeur diffère du 9V45 utilisé en 0.51.0. Pour estimer les gains de version, utiliser les campagnes appariées.

| Configuration | 0.51.0 | 0.52.0 |
|---|---:|---:|
| Rust seul | 16 / 16 | 16 / 16 |
| Worker WebAssembly | 15 / 8 | 14 / 8 |
| Worker natif | 15 / 11 | 14 / 11 |
| Automatique | 15 / 12 | 14 / 11 |

Le produit vectoriel reste derrière MATLAB dans les trois modes avec worker. La SVD fixe est également plus lente en natif et en automatique, la FFT fixe en portable. Les mesures des deux scénarios à entrées variables ciblés dans cette version sont exprimées en millisecondes.

| Scénario | MATLAB | Rust seul | WebAssembly avec worker | Natif avec worker | Automatique |
|---|---:|---:|---:|---:|---:|
| FFT complexe de longueur 997 | 0,501 | 0,030 | 0,254 | 0,155 | 0,153 |
| SVD variable 40 × 40 | 0,503 | 0,099 | 0,403 | 0,254 | 0,277 |

Le [contrôle de parité](../test/parity/scripts052.m) ajoute indépendamment une FFT de 1 009 points, son inverse et une SVD 31 × 29. Les erreurs absolues maximales du fichier comparison.json archivé sont respectivement de 1,75 × 10⁻¹³, 3,25 × 10⁻¹⁵ et 8 × 10⁻¹⁵ au plus.

## Version 0.51.0 · MATLAB R2025b Update 7 · Linux x64

[Exécution](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50787219664) · [Données brutes](benchmark-0.51.0.json) · [Mesures appariées](performances-051.md)

Le commit 5a4af56 a été mesuré sur AMD EPYC 9V45. Le banc vérifie 149 800 valeurs et conserve 31 durées après cinq chauffes. La simulation inclut un modèle SLX pris en charge. Les durées excluent l’activation de VS Code et le rendu. Les entrées fixes peuvent être mises en cache. Les valeurs sont des nombres de scénarios sur 16 avec une durée inférieure à MATLAB, médiane / P95. Le processeur diffère entre les deux campagnes. Ces comptes ne mesurent pas directement l’effet du changement de version.

| Mode | 0.50.0 | 0.51.0 |
|---|---:|---:|
| Rust seul | 16 / 16 | 16 / 16 |
| Worker WebAssembly | 14 / 6 | 15 / 8 |
| Worker natif | 14 / 11 | 15 / 11 |
| Automatique | 13 / 11 | 15 / 12 |

## Version 0.50.0 · MATLAB R2025b Update 7 · Linux x64

[Exécution](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50764875283) · [Données complètes](benchmark-0.50.0.json) · [Comparaison alternée sous Windows](performances-050.md)

Le commit b8fe33b a été mesuré sur Intel(R) Xeon(R) 6975P-C. Chaque scénario conserve 31 mesures après cinq passages de chauffe. Les scripts fixes peuvent profiter des caches. Les 149 800 valeurs finales sont comparées à MATLAB avant création du rapport. Les workers incluent les communications et excluent VS Code et le dessin. La simulation utilise le modèle SLX pris en charge.

Nombre de durées inférieures à MATLAB sur 16 scénarios, médiane / p95. Les processeurs et runners diffèrent entre versions. Ces comptes ne mesurent donc pas une accélération entre les deux versions.

| Mode | 0.49 | 0.50 |
|---|---:|---:|
| rust | 16 / 16 | 16 / 16 |
| vsix | 14 / 8 | 14 / 6 |
| native | 15 / 11 | 14 / 11 |
| auto | 15 / 12 | 13 / 11 |

Durées en ms, médiane / p95. Le mode vsix désigne le portable.

| Scénario | Valeurs | MATLAB | Rust | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|---:|
| matrix | 16384 | 0,3450 / 0,3640 | 0,0233 / 0,0241 | 0,1109 / 0,1924 | 0,1150 / 0,2321 | 0,1095 / 0,2891 |
| large | 65536 | 1,5100 / 1,5320 | 0,1817 / 0,2028 | 0,2208 / 0,3002 | 0,2952 / 0,3621 | 0,2586 / 0,4368 |
| power | 4096 | 0,0730 / 0,0905 | 0,0109 / 0,0113 | 0,0614 / 0,1091 | 0,0839 / 0,2150 | 0,0815 / 0,1336 |
| fourier | 8192 | 0,1820 / 0,2065 | 0,0589 / 0,0609 | 0,2129 / 0,3901 | 0,1586 / 0,2644 | 0,1618 / 0,2951 |
| filtering | 16384 | 0,3710 / 0,3885 | 0,1635 / 0,1843 | 0,3420 / 0,6733 | 0,3581 / 0,5048 | 0,4012 / 0,5342 |
| singular | 40 | 0,1080 / 0,1345 | 0,0034 / 0,0036 | 0,0536 / 0,1365 | 0,0925 / 0,2191 | 0,0887 / 0,1990 |
| response | 2001 | 1,5030 / 1,5815 | 0,0528 / 0,0564 | 0,1205 / 0,1455 | 0,1439 / 0,2263 | 0,1329 / 0,2456 |
| simulation | 201 | 45,2830 / 48,6480 | 0,0200 / 0,0226 | 0,1471 / 0,7558 | 0,1267 / 0,2609 | 0,1240 / 0,3130 |
| drift | 16384 | 0,7480 / 0,7865 | 0,1329 / 0,1502 | 0,3736 / 0,7031 | 0,2389 / 0,3352 | 0,2461 / 0,4882 |
| sweep | 8192 | 0,6570 / 0,6755 | 0,0968 / 0,1081 | 0,3419 / 0,7863 | 0,2002 / 0,3330 | 0,2048 / 0,4128 |
| solve | 48 | 0,4460 / 0,4850 | 0,0160 / 0,0163 | 0,1086 / 0,1800 | 0,0985 / 0,2092 | 0,0985 / 0,2444 |
| vector | 3072 | 0,0470 / 0,0665 | 0,0106 / 0,0115 | 0,0773 / 1,1954 | 0,0943 / 0,2659 | 0,0786 / 0,7737 |
| changing | 8192 | 0,6680 / 0,6940 | 0,1145 / 0,1245 | 0,4235 / 1,3488 | 0,2066 / 0,3285 | 0,2141 / 0,3102 |
| primefft | 997 | 0,4930 / 0,5215 | 0,0254 / 0,0257 | 0,1624 / 0,9924 | 0,1132 / 0,2009 | 0,1136 / 0,2134 |
| varysvd | 40 | 0,4800 / 0,5005 | 0,0889 / 0,0971 | 0,3210 / 0,9889 | 0,1664 / 0,2853 | 0,1766 / 0,2795 |
| rankpair | 41 | 0,6370 / 0,6600 | 0,0895 / 0,0967 | 0,3396 / 0,9901 | 0,1679 / 0,3208 | 0,1798 / 0,2950 |

- cold · 32,8454 / 41,4840 ms
- warm · 0,0401 / 0,0752 ms
- nativeCold · 23,1581 / 25,2109 ms
- nativeWarm · 0,0713 / 0,1949 ms
- autoCold · 30,4568 / 40,9135 ms
- autoWarm · 0,0218 / 0,0420 ms

## Version 0.49.0 · MATLAB R2025b Update 7 · Linux x64 · AMD EPYC 9V45 96-Core Processor

[MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50299612040) · [Mesures brutes](benchmark-0.49.0.json) · [Contrôle Windows](performances-049.md) · [Rapport interactif](performances-049.html)

Temps en millisecondes, médiane puis 95ᵉ percentile sur 31 passages à chaud. Le banc vérifie 149 800 valeurs finales. Rust mesure le moteur seul. Les colonnes Portable, Natif et Auto incluent le transport avec le worker, sans activation de VS Code ni rendu. Les mesures proviennent du commit 3d9f58c. Le correctif c80fba7 concerne la lecture de petites matrices compactes HDF5 intégrées dans un fichier MAT et ne modifie pas les calculs mesurés. Les scripts à entrée fixe peuvent bénéficier du cache. Les temps des différents runners ne mesurent pas une évolution entre versions.

| Scénario | Valeurs | MATLAB | Rust | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|---:|
| matrix | 16384 | 0,3870 / 0,8830 | 0,0130 / 0,0132 | 0,0635 / 0,1071 | 0,0774 / 0,2893 | 0,0948 / 0,2535 |
| large | 65536 | 1,7590 / 1,8255 | 0,0450 / 0,0654 | 0,1213 / 0,2002 | 0,1102 / 0,2398 | 0,1184 / 0,2590 |
| power | 4096 | 0,1030 / 0,1150 | 0,0060 / 0,0067 | 0,0726 / 0,1433 | 0,0652 / 0,1813 | 0,0803 / 0,1411 |
| fourier | 8192 | 0,1760 / 0,1975 | 0,0374 / 0,0464 | 0,2123 / 0,3253 | 0,1211 / 0,2456 | 0,1200 / 0,2785 |
| filtering | 16384 | 0,4010 / 0,4355 | 0,1092 / 0,1191 | 0,2562 / 0,4520 | 0,3169 / 0,4531 | 0,2957 / 0,4208 |
| singular | 40 | 0,0980 / 0,1170 | 0,0026 / 0,0027 | 0,0432 / 0,0773 | 0,0623 / 0,2142 | 0,0606 / 0,1992 |
| response | 2001 | 1,1170 / 1,2520 | 0,0468 / 0,0469 | 0,0981 / 0,1642 | 0,1045 / 0,2101 | 0,1162 / 0,2344 |
| simulation | 201 | 70,9260 / 110,9985 | 0,0175 / 0,0180 | 0,1296 / 0,3513 | 0,1052 / 0,3046 | 0,1209 / 0,3179 |
| drift | 16384 | 0,6700 / 0,7350 | 0,0823 / 0,0894 | 0,2415 / 0,5031 | 0,1509 / 0,3374 | 0,1498 / 0,2885 |
| sweep | 8192 | 0,5190 / 0,5570 | 0,0731 / 0,0827 | 0,2294 / 1,1479 | 0,1398 / 0,3019 | 0,1587 / 0,3085 |
| solve | 48 | 0,3500 / 0,3910 | 0,0121 / 0,0123 | 0,0951 / 1,6325 | 0,0696 / 0,2225 | 0,0725 / 0,2397 |
| vector | 3072 | 0,0450 / 0,0535 | 0,0075 / 0,0076 | 0,0856 / 1,0068 | 0,0810 / 0,3060 | 0,0790 / 0,1838 |
| changing | 8192 | 0,5340 / 0,5850 | 0,0866 / 0,0939 | 0,2858 / 0,4239 | 0,1581 / 0,3073 | 0,1603 / 0,3088 |
| primefft | 997 | 0,3660 / 0,3920 | 0,0190 / 0,0194 | 0,1379 / 0,7106 | 0,0872 / 0,2058 | 0,0888 / 0,2645 |
| varysvd | 40 | 0,3850 / 0,4210 | 0,0818 / 0,0857 | 0,2720 / 0,3907 | 0,1567 / 0,2730 | 0,1607 / 0,2782 |
| rankpair | 41 | 0,5210 / 0,5640 | 0,0822 / 0,0892 | 0,3268 / 0,9867 | 0,1689 / 0,2750 | 0,1607 / 0,2881 |

Les produits vectoriels restent plus rapides sous MATLAB que via les trois workers. Le portable garde un temps médian plus court sur 14 cas et un 95ᵉ percentile plus court sur 8 cas. La simulation porte sur un modèle de décroissance très court dont la durée côté Simulink inclut les frais de lancement. Ce résultat ne se généralise pas aux autres modèles.

## Version 0.48.0 · MATLAB R2025b Update 7 · Linux x64 · Intel Xeon 6975P-C

[MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50276290639) · [Mesures brutes](benchmark-0.48.0.json) · [Contrôle Windows](performances-048.md) · [Rapport interactif](performances-048.html)

Temps en millisecondes, médiane puis 95ᵉ percentile sur 31 passages à chaud. Le banc vérifie 149 800 valeurs finales. Rust mesure le moteur seul. Les colonnes Portable, Natif et Auto incluent le transport avec le worker, sans activation de VS Code ni rendu. Les mesures proviennent du commit e0654a2. Les VSIX de livraison du commit e858e80 incluent aussi la correction du panneau de variables et des tests de l’interface. Le moteur et le worker sont inchangés. Les scripts à entrée fixe peuvent bénéficier du cache. Les temps des différents runners ne mesurent pas une évolution entre versions.

| Scénario | Valeurs | MATLAB | Rust | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|---:|
| matrix | 16384 | 0,3400 / 0,3565 | 0,0232 / 0,0235 | 0,1066 / 0,1802 | 0,1214 / 0,3835 | 0,1211 / 0,3108 |
| large | 65536 | 1,5030 / 1,5280 | 0,1707 / 0,2082 | 0,2229 / 0,2976 | 0,2525 / 0,4056 | 0,2582 / 0,3922 |
| power | 4096 | 0,0740 / 0,0890 | 0,0099 / 0,0103 | 0,0752 / 0,1194 | 0,0912 / 0,2127 | 0,0645 / 0,1292 |
| fourier | 8192 | 0,1830 / 0,2010 | 0,0582 / 0,0695 | 0,2227 / 0,3582 | 0,1530 / 0,2784 | 0,1532 / 0,2678 |
| filtering | 16384 | 0,3720 / 0,3885 | 0,1697 / 0,1896 | 0,2893 / 0,4966 | 0,3544 / 0,4654 | 0,3626 / 0,5019 |
| singular | 40 | 0,1110 / 0,1415 | 0,0033 / 0,0035 | 0,0543 / 0,0882 | 0,0549 / 0,2285 | 0,0765 / 0,2620 |
| response | 2001 | 1,4940 / 1,5840 | 0,0528 / 0,0624 | 0,1191 / 0,1412 | 0,1395 / 0,2376 | 0,1409 / 0,2454 |
| simulation | 201 | 53,0730 / 55,9070 | 0,0205 / 0,0215 | 0,1849 / 0,4980 | 0,1403 / 0,2748 | 0,1288 / 0,3782 |
| drift | 16384 | 0,7650 / 0,7825 | 0,1549 / 0,1759 | 0,7189 / 0,7772 | 0,2790 / 0,4079 | 0,3085 / 0,4497 |
| sweep | 8192 | 0,6600 / 0,6925 | 0,0976 / 0,1094 | 0,3732 / 0,7982 | 0,2067 / 0,3795 | 0,1847 / 0,3733 |
| solve | 48 | 0,4660 / 0,4910 | 0,0174 / 0,0176 | 0,1159 / 0,2744 | 0,1010 / 0,2157 | 0,0758 / 0,2706 |
| vector | 3072 | 0,0470 / 0,0575 | 0,0105 / 0,0118 | 0,0962 / 0,1420 | 0,1225 / 0,3096 | 0,0678 / 0,2377 |
| changing | 8192 | 0,6770 / 0,7160 | 0,1162 / 0,1264 | 0,3673 / 1,2027 | 0,2315 / 0,3238 | 0,2172 / 0,4524 |
| primefft | 997 | 0,4950 / 0,5145 | 0,0257 / 0,0296 | 0,1692 / 1,4028 | 0,1151 / 0,2151 | 0,0976 / 0,2168 |
| varysvd | 40 | 0,5080 / 0,5310 | 0,0888 / 0,0977 | 0,2811 / 0,4954 | 0,2043 / 0,3225 | 0,1902 / 0,3080 |
| rankpair | 41 | 0,6620 / 0,7070 | 0,0889 / 0,0979 | 0,3602 / 0,7151 | 0,1720 / 0,2827 | 0,1751 / 0,3008 |

Les produits vectoriels restent plus rapides sous MATLAB que via les trois workers. Le portable garde un temps médian plus court sur 13 cas et un 95ᵉ percentile plus court sur 8 cas. La simulation porte sur un modèle de décroissance très court dont la durée côté Simulink inclut les frais de lancement. Ce résultat ne se généralise pas aux autres modèles.

## Version 0.47.0 · MATLAB R2025b Update 7 · Linux x64 · AMD EPYC 9V74

[MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50268992425) · [Mesures brutes](benchmark-0.47.0.json) · [Contrôle Windows](performances-047.md) · [Rapport interactif](performances-047.html)

Temps en millisecondes, médiane puis 95ᵉ percentile sur 31 passages à chaud. Le banc vérifie 149 800 valeurs finales. Rust mesure le moteur seul. Les colonnes Portable, Natif et Auto incluent le transport avec le worker, sans activation de VS Code ni rendu. Les paquets de mesure et de livraison suivent deux compilations distinctes du commit 069633f. Les scripts à entrée fixe peuvent bénéficier du cache. Les temps des différents runners ne mesurent pas une évolution entre versions.

| Scénario | Valeurs | MATLAB | Rust | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|---:|
| matrix | 16384 | 0,6570 / 0,6840 | 0,0315 / 0,0321 | 0,1680 / 0,2122 | 0,2366 / 0,4128 | 0,1969 / 0,4335 |
| large | 65536 | 3,0520 / 3,1015 | 0,1117 / 0,1290 | 0,2760 / 0,3188 | 0,2803 / 0,4772 | 0,2953 / 0,4821 |
| power | 4096 | 0,1840 / 0,1975 | 0,0117 / 0,0121 | 0,1539 / 0,2126 | 0,1597 / 0,3275 | 0,1404 / 0,2061 |
| fourier | 8192 | 0,3130 / 0,3400 | 0,0707 / 0,0784 | 0,2784 / 0,6207 | 0,2734 / 0,4193 | 0,2894 / 0,4538 |
| filtering | 16384 | 0,6820 / 0,7030 | 0,1997 / 0,2142 | 0,4327 / 0,8843 | 0,5302 / 0,6837 | 0,5521 / 0,7039 |
| singular | 40 | 0,1590 / 0,1855 | 0,0047 / 0,0050 | 0,1104 / 0,1714 | 0,1568 / 0,3364 | 0,1430 / 0,3750 |
| response | 2001 | 1,7690 / 1,9995 | 0,2301 / 0,2452 | 0,5361 / 0,6038 | 0,4082 / 0,5759 | 0,3991 / 0,5511 |
| simulation | 201 | 71,6250 / 76,3635 | 0,0333 / 0,0359 | 0,2853 / 0,5637 | 0,2425 / 0,4801 | 0,2770 / 0,5371 |
| drift | 16384 | 1,1910 / 1,2220 | 0,2285 / 0,2455 | 0,9140 / 0,9480 | 0,3850 / 0,5609 | 0,3973 / 0,5761 |
| sweep | 8192 | 0,8380 / 0,8815 | 0,1230 / 0,1345 | 0,4421 / 0,9977 | 0,3042 / 0,4751 | 0,3297 / 0,4986 |
| solve | 48 | 0,5900 / 0,6320 | 0,0216 / 0,0219 | 0,2191 / 0,2639 | 0,2004 / 0,4170 | 0,1674 / 0,3939 |
| vector | 3072 | 0,0790 / 0,0925 | 0,0154 / 0,0159 | 0,1438 / 1,0349 | 0,1662 / 0,4488 | 0,1721 / 0,3420 |
| changing | 8192 | 0,8810 / 0,9070 | 0,1473 / 0,1682 | 0,5351 / 1,3450 | 0,3054 / 0,5135 | 0,3129 / 0,4675 |
| primefft | 997 | 0,5930 / 0,6315 | 0,0350 / 0,0358 | 0,2753 / 1,2589 | 0,2003 / 0,3650 | 0,2090 / 0,3780 |
| varysvd | 40 | 0,6110 / 0,6360 | 0,1272 / 0,1372 | 0,4946 / 0,6456 | 0,3035 / 0,5275 | 0,3318 / 0,4952 |
| rankpair | 41 | 0,8200 / 0,8585 | 0,1286 / 0,1370 | 0,5018 / 0,9871 | 0,3307 / 0,4734 | 0,3024 / 0,5138 |

Les produits vectoriels restent plus rapides sous MATLAB que via les trois workers. Le portable garde un temps médian plus court sur 15 cas, mais son 95ᵉ percentile ne gagne que sur 7 cas. La simulation porte sur un modèle de décroissance très court dont la durée côté Simulink inclut les frais de lancement. Ce résultat ne se généralise pas aux autres modèles.

## Version 0.46.0 · MATLAB R2025b Update 7 · Linux x64 · AMD EPYC 9V74

[Résultats MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50262855396) · [Données brutes](benchmark-0.46.0.json) · [Comparaison locale des VSIX 0.45.2 et 0.46.0](performances-046.md)

Chaque cellule donne la médiane et le 95ᵉ percentile en millisecondes sur 31 passages à chaud. Le banc contrôle les 149 800 valeurs finales avant de produire le tableau. La colonne Rust mesure le moteur seul. Les trois dernières incluent les communications avec le worker des paquets produits par le workflow numérique, hors activation de VS Code et dessin. Les artefacts de distribution sont construits séparément à partir du même commit 67f66e3. Les machines diffèrent du précédent banc Linux.

| Scénario | Valeurs | MATLAB | Rust | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|---:|
| matrix | 16384 | 0,5120 / 0,5465 | 0,0245 / 0,0251 | 0,1241 / 0,1791 | 0,1674 / 0,3189 | 0,1436 / 0,3228 |
| large | 65536 | 2,3440 / 2,4275 | 0,0869 / 0,0967 | 0,2053 / 0,2443 | 0,2083 / 0,3554 | 0,2181 / 0,3639 |
| power | 4096 | 0,1430 / 0,1560 | 0,0091 / 0,0092 | 0,1129 / 0,1484 | 0,1636 / 0,2600 | 0,1053 / 0,1638 |
| fourier | 8192 | 0,2420 / 0,2810 | 0,0545 / 0,0637 | 0,2275 / 0,5893 | 0,2107 / 0,3313 | 0,1905 / 0,3452 |
| filtering | 16384 | 0,5260 / 0,5405 | 0,1534 / 0,1631 | 0,3142 / 0,6228 | 0,4114 / 0,5675 | 0,4273 / 0,5586 |
| singular | 40 | 0,1240 / 0,1450 | 0,0036 / 0,0039 | 0,0813 / 0,1328 | 0,1438 / 0,2580 | 0,1475 / 0,2870 |
| response | 2001 | 1,3230 / 1,4065 | 0,1793 / 0,1959 | 0,3028 / 0,4430 | 0,2907 / 0,4384 | 0,3050 / 0,4447 |
| simulation | 201 | 56,0930 / 61,9420 | 0,0258 / 0,0316 | 0,2023 / 0,3671 | 0,1871 / 0,3291 | 0,2155 / 0,3962 |
| drift | 16384 | 0,9110 / 0,9430 | 0,1741 / 0,1863 | 0,6933 / 0,7429 | 0,2994 / 0,4348 | 0,3066 / 0,4496 |
| sweep | 8192 | 0,6460 / 0,6700 | 0,0949 / 0,1051 | 0,3549 / 1,1881 | 0,2157 / 0,3698 | 0,2313 / 0,3803 |
| solve | 48 | 0,4520 / 0,4990 | 0,0172 / 0,0176 | 0,1698 / 1,4042 | 0,1248 / 0,3089 | 0,1462 / 0,3201 |
| vector | 3072 | 0,0610 / 0,0750 | 0,0119 / 0,0121 | 0,1108 / 0,9228 | 0,1279 / 0,3267 | 0,1295 / 0,2482 |
| changing | 8192 | 0,6790 / 0,7140 | 0,1148 / 0,1246 | 0,3982 / 1,2598 | 0,2566 / 0,4112 | 0,2355 / 0,3956 |
| primefft | 997 | 0,4560 / 0,4740 | 0,0278 / 0,0283 | 0,2081 / 0,9990 | 0,1787 / 0,2908 | 0,1793 / 0,2913 |
| varysvd | 40 | 0,4660 / 0,4800 | 0,0968 / 0,1027 | 0,3844 / 0,9932 | 0,2392 / 0,3911 | 0,2306 / 0,3709 |
| rankpair | 41 | 0,6270 / 0,6595 | 0,0982 / 0,1049 | 0,3175 / 0,5843 | 0,2458 / 0,3608 | 0,2442 / 0,3979 |

Pour le démarrage du worker et la première requête, la médiane de 11 essais est de 36,65 ms en portable, 26,12 ms en natif et 37,77 ms en automatique. Une requête scalaire à chaud prend respectivement 0,0340, 0,0961 et 0,0579 ms en médiane.

La simulation utilise le modèle de décroissance exporté. Ce cas très court inclut les coûts propres au lancement de la simulation côté Simulink. Le résultat ne prédit pas les temps d’un autre modèle. Pour les scripts fixes, la mise en cache peut intervenir. Les cas variables sollicitent d’autres chemins.

## Version 0.45.0 du 17 décembre 2026

[Rapport interactif](performances-0.45.0.html) · [Données brutes](benchmark-0.45.0.json) · [Référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50073278185) · [Six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50073278505)

### Ce que mesurent les bancs

Le [banc de session](bench-037.cjs) inclut TypeScript, les communications et le calcul, hors ouverture de VS Code et dessin. Une affectation répétée sans entrée externe peut désormais éviter un aller-retour. Le [banc des spectres variables](bench-spectrum-045.cjs) contourne cette réutilisation et mesure la requête du worker. Les tests de WebGL mesurent séparément l’interaction dans la visionneuse. Les durées de ces bancs ne s’additionnent pas.

Le [premier essai](https://github.com/MariusYvard/matlab-free-vscode/commit/b6ca8a21c3490945900c590b91d1d03463ed0f6b) réexaminait à chaque répétition les scripts incompatibles avec le cache. Sur cinq paires Linux, le facteur médian pour la résolution identique était de 0,790 en portable et 0,870 en natif. Une expérience Windows sur le même moteur et 301 essais a isolé le coût de cette vérification. Le [correctif](https://github.com/MariusYvard/matlab-free-vscode/commit/f0ae2c40e963c2aa051cdbca086a0a39431176f5) mémorise le dernier refus et exécute toujours la commande. Les tableaux suivants portent sur cette seconde compilation.

### Les 16 scénarios face à MATLAB R2025b

Chaque cellule donne la médiane puis le 95ᵉ percentile, en millisecondes, sur le même hôte Linux x64 (Intel Xeon 6975P-C). Cinq passages de chauffe précèdent les 31 mesures. Les scripts incluent la préparation des données dans le code chronométré. Le banc mesure la requête du moteur, hors interface de VS Code. Les scripts identiques peuvent bénéficier des caches. Les cas variables modifient une ou plusieurs entrées à chaque passage.

| Scénario | MATLAB | Portable | Auto | Natif | Rust seul |
|---|---:|---:|---:|---:|---:|
| [Produit 128 × 128](../test/perf/matrix.m) | 0,347 / 0,366 | 0,091 / 0,154 | 0,128 / 0,341 | 0,111 / 0,303 | 0,023 / 0,029 |
| [Produit 256 × 256](../test/perf/large.m) | 1,512 / 1,543 | 0,255 / 0,329 | 0,277 / 0,685 | 0,267 / 0,387 | 0,143 / 0,165 |
| [Puissance matricielle](../test/perf/power.m) | 0,073 / 0,091 | 0,062 / 0,128 | 0,072 / 0,131 | 0,096 / 0,188 | 0,010 / 0,011 |
| [FFT fixe, 8 192 points](../test/perf/fourier.m) | 0,181 / 0,210 | 0,309 / 0,517 | 0,174 / 0,311 | 0,175 / 0,294 | 0,058 / 0,071 |
| [Filtrage](../test/perf/filtering.m) | 0,372 / 0,400 | 0,320 / 0,593 | 0,362 / 0,540 | 0,375 / 0,568 | 0,164 / 0,191 |
| [SVD fixe](../test/perf/singular.m) | 0,110 / 0,148 | 0,055 / 0,095 | 0,086 / 0,200 | 0,073 / 0,244 | 0,003 / 0,004 |
| [Réponse indicielle](../test/perf/response.m) | 1,549 / 1,630 | 0,243 / 0,390 | 0,281 / 0,386 | 0,228 / 0,364 | 0,157 / 0,166 |
| [Modèle de décroissance](../test/perf/measure.m) | 52,906 / 56,086 | 0,140 / 0,336 | 0,129 / 0,366 | 0,129 / 0,268 | 0,020 / 0,021 |
| [Produit variable 128 × 128](../test/perf/drift.m) | 0,770 / 0,833 | 0,448 / 0,521 | 0,242 / 0,368 | 0,251 / 0,395 | 0,154 / 0,174 |
| [FFT à une fréquence variable](../test/perf/sweep.m) | 0,678 / 0,703 | 0,357 / 0,805 | 0,207 / 0,419 | 0,198 / 0,336 | 0,096 / 0,106 |
| [Système linéaire 48 × 48](../test/perf/solve.m) | 0,466 / 0,520 | 0,106 / 0,808 | 0,102 / 0,233 | 0,072 / 0,231 | 0,017 / 0,018 |
| [Produits vectoriels](../test/perf/vector.m) | 0,048 / 0,062 | 0,082 / 0,431 | 0,064 / 0,265 | 0,093 / 0,279 | 0,010 / 0,012 |
| [FFT à deux fréquences variables](../test/perf/changing.m) | 0,686 / 0,711 | 0,277 / 1,662 | 0,196 / 0,319 | 0,208 / 0,332 | 0,115 / 0,125 |
| [FFT complexe, 997 points](../test/perf/primefft.m) | 0,502 / 0,529 | 0,158 / 1,424 | 0,094 / 0,218 | 0,105 / 0,230 | 0,025 / 0,031 |
| [SVD variable](../test/perf/varysvd.m) | 0,491 / 0,553 | 0,265 / 0,513 | 0,178 / 0,302 | 0,180 / 0,370 | 0,089 / 0,098 |
| [SVD et rang](../test/perf/rankpair.m) | 0,665 / 0,694 | 0,349 / 0,538 | 0,172 / 0,326 | 0,197 / 0,335 | 0,089 / 0,098 |

Pour le modèle de décroissance, MATLAB appelle Simulink avec le modèle déjà chargé. MATLAB Free simule le diagramme déjà lu. Les deux appels ne mobilisent pas les mêmes services. Pour les détails, voir [le script MATLAB](../test/perf/measure.m), [le banc des VSIX](../test/perf/worker.cjs) et [le calcul des percentiles](../test/perf/report.py).

### Comparaison avec la 0.44.0

[Paire 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50074886323) · [Paire 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50074913162) · [Paire 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50074943775) · [Paire 4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50074973649) · [Paire 5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50074995845)

Chaque paire partage un hôte Linux x64 et alterne l’ordre d’appel. Les colonnes de temps donnent la médiane des cinq médianes en ms. Les facteurs sont les médianes des cinq rapports 0.44 / 0.45 au percentile indiqué. Un facteur supérieur à 1 indique une accélération. Le décompte porte sur les gains en médiane. Les durées et les rapports sont agrégés séparément. Les différences proches de 1 et les p95 de séries courtes sont sensibles à la charge.

Le nouveau banc utilise des matrices de 64 lignes. Les poids des colonnes d’une base orthonormée en cosinus changent à chaque essai. Les 64 valeurs singulières sont vérifiées sur les deux versions, à chaque appel, y compris les 10 appels de chauffe précédant les 101 mesures. Une matrice entièrement dense complète les cas à deux et huit blocs. Le chargement de la matrice et la lecture du spectre sont exclus. Les autres cas SVD portent sur une matrice de 40 × 40 avec une entrée fixe ou un déphasage variable. La [méthode de calcul](rust.md) précise les conditions d’admission.

| Scénario | 0.44.0 (ms) | 0.45.0 (ms) | Facteur p50 | Facteur p95 | Gains |
|---|---:|---:|---:|---:|---:|
| WASM · blocs de 8 | 0,2947 | 0,1408 | 2,072 | 2,111 | 5/5 |
| WASM · blocs de 32 | 0,4403 | 0,2190 | 1,971 | 2,276 | 5/5 |
| WASM · témoin dense 64 × 64 | 0,3478 | 0,3430 | 1,014 | 1,008 | 4/5 |
| WASM · 1 calcul | 0,0235 | 0,0232 | 0,985 | 0,954 | 2/5 |
| WASM · 3 scripts | 0,0578 | 0,0577 | 1,011 | 1,014 | 4/5 |
| WASM · 16 scripts | 0,0656 | 0,0647 | 0,993 | 1,044 | 1/5 |
| WASM · 32 scripts | 0,0838 | 0,0826 | 1,033 | 1,090 | 5/5 |
| WASM · Constante identique | 0,0050 | 0,0094 | 0,793 | 0,811 | 0/5 |
| WASM · Affectation variable | 0,0185 | 0,0183 | 1,011 | 1,051 | 4/5 |
| WASM · Trajectoire 3D | 0,3077 | 0,2557 | 1,371 | 6,857 | 5/5 |
| WASM · Deux calculs et affichage | 0,0648 | 0,0644 | 1,043 | 1,606 | 4/5 |
| WASM · Galerie | 0,2968 | 0,2980 | 0,996 | 1,862 | 2/5 |
| WASM · Système identique | 0,0763 | 0,0721 | 1,059 | 0,930 | 4/5 |
| WASM · Filtrage | 0,3289 | 0,3395 | 1,001 | 1,002 | 3/5 |
| WASM · Résolution 48 × 48 | 0,1039 | 0,1059 | 1,009 | 1,059 | 3/5 |
| WASM · SVD constante | 0,0738 | 0,0052 | 13,686 | 10,466 | 5/5 |
| WASM · SVD variable | 0,3008 | 0,3023 | 0,998 | 0,952 | 2/5 |
| WASM · FFT 8 192 | 0,2172 | 0,2213 | 0,987 | 1,112 | 2/5 |
| WASM · FFT première | 0,1614 | 0,1639 | 0,973 | 1,209 | 1/5 |
| WASM · Trace courte | 0,2264 | 0,2142 | 1,008 | 0,612 | 3/5 |
| WASM · Démarrage | 26,1465 | 26,1345 | 1,000 | 1,013 | 4/5 |
| Natif · blocs de 8 | 0,3073 | 0,1568 | 1,810 | 1,425 | 5/5 |
| Natif · blocs de 32 | 0,3970 | 0,2269 | 1,750 | 1,880 | 5/5 |
| Natif · témoin dense 64 × 64 | 0,3681 | 0,3701 | 0,995 | 1,018 | 2/5 |
| Natif · 1 calcul | 0,1054 | 0,1096 | 1,004 | 1,081 | 3/5 |
| Natif · 3 scripts | 0,0912 | 0,0851 | 0,991 | 0,951 | 2/5 |
| Natif · 16 scripts | 0,1001 | 0,1043 | 0,995 | 0,978 | 2/5 |
| Natif · 32 scripts | 0,1093 | 0,0993 | 1,012 | 0,999 | 3/5 |
| Natif · Constante identique | 0,0034 | 0,0034 | 1,015 | 0,734 | 4/5 |
| Natif · Affectation variable | 0,1130 | 0,1054 | 1,071 | 1,054 | 4/5 |
| Natif · Trajectoire 3D | 0,5425 | 0,5281 | 1,065 | 5,485 | 5/5 |
| Natif · Deux calculs et affichage | 0,1140 | 0,1145 | 0,996 | 1,048 | 2/5 |
| Natif · Galerie | 0,3803 | 0,3716 | 1,019 | 0,253 | 4/5 |
| Natif · Système identique | 0,1066 | 0,1085 | 0,930 | 0,938 | 2/5 |
| Natif · Filtrage | 0,3643 | 0,3189 | 1,101 | 1,146 | 4/5 |
| Natif · Résolution 48 × 48 | 0,1347 | 0,1170 | 1,092 | 1,019 | 4/5 |
| Natif · SVD constante | 0,1458 | 0,0072 | 18,543 | 18,464 | 5/5 |
| Natif · SVD variable | 0,2378 | 0,2415 | 0,993 | 1,005 | 2/5 |
| Natif · FFT 8 192 | 0,2024 | 0,2270 | 1,007 | 0,942 | 3/5 |
| Natif · FFT première | 0,1436 | 0,1320 | 1,034 | 0,845 | 4/5 |
| Natif · Trace courte | 0,1715 | 0,1761 | 0,974 | 0,961 | 1/5 |
| Natif · Démarrage | 31,6134 | 31,2385 | 1,006 | 1,000 | 4/5 |
| WASM direct · Rampe | 0,8298 | 0,8157 | 1,008 | 0,998 | 3/5 |
| WASM direct · Boîtier | 2,1195 | 2,2785 | 0,943 | 1,013 | 1/5 |
| WASM direct · Croissance | 1,0145 | 1,0181 | 1,006 | 1,002 | 4/5 |
| WASM direct · Joule variable | 0,5037 | 0,5149 | 0,984 | 0,998 | 0/5 |
| WASM · 1 puis total | 0,1692 | 0,1608 | 1,026 | 1,058 | 3/5 |
| WASM · 1 puis matrice | 0,1286 | 0,1255 | 1,010 | 1,019 | 3/5 |
| WASM · 1 puis lecture suivante | 0,0595 | 0,0589 | 1,061 | 0,964 | 5/5 |
| WASM · 3 puis total | 0,1506 | 0,1454 | 1,028 | 0,994 | 4/5 |
| WASM · 3 puis matrice | 0,1063 | 0,1025 | 1,064 | 1,081 | 4/5 |
| WASM · 3 puis lecture suivante | 0,0490 | 0,0475 | 1,096 | 1,166 | 4/5 |
| WASM · 8 puis total | 0,1825 | 0,1742 | 1,063 | 0,995 | 5/5 |
| WASM · 8 puis matrice | 0,1102 | 0,1042 | 1,058 | 0,955 | 5/5 |
| WASM · 8 puis lecture suivante | 0,0493 | 0,0441 | 1,095 | 1,044 | 5/5 |
| WASM · 16 puis total | 0,1896 | 0,1808 | 1,039 | 1,130 | 5/5 |
| WASM · 16 puis matrice | 0,0879 | 0,0866 | 1,045 | 1,225 | 4/5 |
| WASM · 16 puis lecture suivante | 0,0411 | 0,0396 | 1,011 | 1,084 | 3/5 |
| WASM direct · feedback | 0,4777 | 0,4615 | 1,014 | 0,881 | 3/5 |
| WASM direct · asservissement | 0,3882 | 0,3879 | 1,001 | 0,973 | 3/5 |
| WASM direct · raide | 0,4202 | 0,4161 | 1,007 | 1,004 | 4/5 |

La 0.45 réduit la médiane dans 20 des 28 cas du banc général portable et 19 des 28 cas natifs, d’après la médiane des rapports. Le rapport interactif présente également les cas défavorables. Les scripts identiques qui ne relisent pas leur propre sortie profitent du cache de l’hôte. Les facteurs de 13,686 et 18,543 pour la SVD constante ne mesurent donc pas la vitesse de décomposition.

Pour les huit blocs indépendants de 8 × 8, les facteurs médians sont de 2,072 en portable et 1,810 en natif. L’écart absolu maximal du banc à spectre connu ne dépasse pas 1,69 × 10⁻¹⁴. Les cas denses changent peu. La [modification d’un seul coefficient](bench-svd-cache.cjs) sur une matrice de 64 × 64 donne des facteurs de 0,989 et 1,003 en médiane. Le p95 du worker portable pour la répétition directe de `s=svd(A);` se dégrade (facteur 0,601).

La trajectoire 3D accélère sur les cinq paires dans les deux modes avant rendu. Les p95 restent dispersés. En natif, le p95 de la galerie recule avec un facteur de 0,253 malgré une faible amélioration de la médiane. En portable, l’affectation d’une constante identique ralentit dans les cinq paires. Le cas du boîtier thermique recule sur quatre campagnes. Le système répété revient à un facteur médian de 1,059 en portable et reste en retrait en natif (0,930). Les cinq paires avant et les cinq paires après correction n’utilisent pas nécessairement les mêmes processeurs.

Le pic de mémoire résidente médian du processus Node sur le scénario de multiplication passe de 88 960 à 89 056 Kio en portable et de 69 492 à 69 524 Kio en natif. Le processus enfant natif et la fenêtre de VS Code ne sont pas inclus.

### Vérifications scientifiques et simulations

La [référence MATLAB](../test/parity/reference.m) compte 354 sorties sur 89 289 valeurs par configuration. Elle inclut [24 sorties et 109 valeurs](../test/parity/reductions.m) pour les réductions, complétées par [4 500 valeurs NumPy](../test/parity/check_reductions.py). Le banc chronométré contrôle séparément 149 800 valeurs finales. Les 49 exemples .m lus isolément donnent les mêmes 44 réussites et cinq erreurs avant et après formatage. Les essais de projets résolvent aussi les dépendances de `measure.m`, `calibration.m`, `portable.m` et `Amplifier.m`.

Sur Linux x64 (Intel Xeon 6975P-C), les 354 sorties sont conformes pour Rust seul et pour les trois modes du worker. Les 24 nouvelles sorties ont un écart nul. Sur les 16 scénarios, les médianes de Rust seul sont inférieures à celles de MATLAB dans 16 cas, celles du worker automatique dans 15, celles du portable dans 14 et celles du natif dans 13. Au p95, les décomptes sont respectivement de 16, 11, 8 et 11. Le scénario `vector` résiste aux trois workers. Les mesures MATLAB proviennent d’un seul hôte et excluent le lancement de VS Code et l’affichage. Elles ne démontrent pas un avantage général sur MATLAB.

| Première affectation du worker | À froid p50 / p95 (ms) | À chaud p50 / p95 (ms) |
|---|---:|---:|
| Portable | 34,916 / 41,526 | 0,021 / 0,037 |
| Natif | 24,543 / 26,710 | 0,086 / 0,191 |
| Automatique | 35,694 / 40,724 | 0,023 / 0,079 |

Les contrôles Windows reproduisent les 354 résultats dans les trois modes avant et après formatage. Les 330 sorties communes conservent les mêmes rapports qu’en 0.44. Le script `mesures/blocks.py` de l’archive confronte 24 matrices réelles et complexes à SciPy, avec et sans déficit de rang, avant et après réintroduction de couplages hors diagonale. Sur 7 736 valeurs par moteur, l’écart maximal rapporté à la plus grande valeur du spectre reste inférieur à 1,01 × 10⁻¹⁴. Le test vérifie aussi la lecture d’une copie intacte. Les contrôles existants couvrent notamment 5 120 autres valeurs spectrales et 13 376 valeurs pour les résolutions par moteur.

Dans les VSIX portable et Windows, [le relais](physique-045.md) donne 0,241 à 2 s avec un pas de sortie de 1 ms. Sur 2 001 échantillons, les écarts maximaux à la solution triangulaire sont inférieurs à 5 × 10⁻¹⁶ pour les deux variantes de RK4 et 2,71 × 10⁻¹¹ pour TR-BDF2. En 0.44, ce dernier échouait sur le même modèle. Les trois températures de la chaîne de quatre masses restent à moins de 7,44 × 10⁻⁸ K de la solution analytique sur 6 003 valeurs par moteur. Ces cas ne démontrent pas de parité générale avec Simulink ou Simscape.

Le modèle complémentaire [d’anneau thermique](physique-045.md#anneau-thermique-à-huit-nœuds) vérifie 14 024 températures par moteur face à une exponentielle matricielle indépendante. La visionneuse a ouvert les 46 blocs et 64 connexions du fichier MDL sous Playwright.

### Interaction 3D

Sur Intel Arc 140V sous Chromium, le survol chaud de 32 768 points passe de 1,145 à 0,265 ms en médiane et de 1,428 à 0,343 ms au p95. Le premier survol isolé passe de 2,7 à 4,2 ms. Pour 8 192 points, le survol chaud passe de 0,735 à 0,195 ms. Chaque série comprend 31 moyennes de 20 déplacements. Le compteur de contrôles WebGL synchrones passe de 37 à zéro pour le retour à l’origine et les 36 rotations du nuage.

| Rotation et lecture d’un pixel | 0.44 p50 / p95 (ms) | 0.45 p50 / p95 (ms) | 0.44 ordre inversé | 0.45 ordre inversé |
|---|---:|---:|---:|---:|
| Nuage 8 192 | 7,00 / 7,50 | 7,20 / 7,95 | 8,20 / 9,50 | 7,50 / 8,10 |
| Nuage 32 768 | 7,40 / 8,05 | 7,20 / 8,00 | 9,80 / 18,25 | 7,20 / 7,75 |
| Maillage | 5,00 / 7,85 | 6,20 / 8,75 | 6,00 / 8,95 | 4,90 / 8,15 |
| Surface | 4,60 / 4,80 | 4,90 / 6,10 | 6,50 / 10,10 | 4,50 / 4,75 |

La première série figure dans le rapport. La visionneuse du correctif est identique octet pour octet à celle du premier paquet 0.45.0 mesuré. Les fichiers `mesures/gpu-confirm-045.json` et `mesures/gpu-confirm-044.json` du ZIP inversent l’ordre des deux versions sur les paquets finaux. Le survol chaud de 32 768 points passe alors de 1,215 à 0,180 ms. La variation de la rotation des grilles entre les deux séries empêche de conclure à un gain systématique.

Dans une webview VS Code 1.150 sous Windows, la médiane de rotation WebGL 2 vaut 6,9 ms pour le maillage et la surface, avec des p95 de 7,15 et 7,75 ms. Le tampon de 1 624 × 944 pixels correspond à une zone de 812 × 472 pixels CSS. Ce test local du dessin ne mesure pas un délai complet jusqu’à l’écran. Dans Chromium avec SwiftShader, les médianes de rotation du maillage et de la surface atteignent 274,1 et 250,8 ms avec WebGL logiciel, contre 167,2 et 84,2 ms en Canvas.

Les [tests de la sonde](../extension/test/gpu-probe.cjs) vérifient les coordonnées et le marqueur avant et après déplacement de la caméra. Le [protocole](gpu-045.md) précise le rayon et l’invalidation de l’index. Les volumes initiaux en géométrie et palette restent de 230 400 octets pour 32 768 points et de 63 339 octets pour une grille régulière de 129 × 161 sommets. La rotation ne retransmet pas ces tableaux. Canvas reste le choix initial.

### Reproduire et poursuivre

Sur une installation de développement, lancer les [tests de compilation](../.github/workflows/checks.yml), le [workflow MATLAB](../.github/workflows/numerical.yml) et les [comparaisons de VSIX](../.github/workflows/compare-vsix.yml). Le [générateur du rapport](report-045.py) attend le répertoire des références enrichi des mesures Windows puis cinq arguments `identifiant=dossier`. Les scripts complémentaires du ZIP se lancent depuis la racine du dépôt. Les utilisateurs de l’extension n’ont pas besoin de ces outils.

Pour la suite, isoler la variance des rotations de surfaces et du premier survol. Examiner ensuite les matrices denses variables et le coût des petites affectations. Pour la simulation, traiter les franchissements multiples sur signaux composites et confronter les réseaux thermiques à davantage de modèles externes.

## Version 0.44.0 du 17 décembre 2026

[Rapport interactif](performances-0.44.0.html) · [Données complètes](benchmark-0.44.0.json) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50061229827) · [Compilation des six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50061230035)

### Contrôle des résultats

Sur Linux x64, les quatre configurations (Rust seul, worker portable, natif et automatique) passent chacune 330 contrôles sur 89 180 valeurs. Les [cumuls](../test/parity/cumulative.m) ajoutent 24 sorties et 288 valeurs. Le [contrôle NumPy](../test/parity/check_cumulative.py) inclut aussi 12 168 valeurs sur d’autres formes, axes et sens de calcul. Le banc de performances vérifie séparément 149 800 valeurs finales sur 16 scénarios.

Les VSIX extraits sous Windows passent le corpus dans les trois modes, avec rapports identiques avant et après formatage. Les 306 sorties communes à la 0.43.0 restent conformes. Les écarts absolus maximaux avec MATLAB changent pour 13 sorties spectrales en portable et 10 en automatique, aucune en natif. Sur ces sorties, le maximum passe de 7,99 × 10⁻¹⁵ à 9,77 × 10⁻¹⁵ en portable et de 7,55 × 10⁻¹⁵ à 7,11 × 10⁻¹⁵ en automatique. Les 24 nouvelles sorties de cumul ne présentent aucun écart sur le banc Linux.

Le script SciPy `mesures/spectra.py` du ZIP vérifie les spectres et les normes de 48 matrices avant et après perturbation, soit 5 120 valeurs par moteur. L’écart maximal rapporté à la plus grande valeur du spectre reste inférieur à 1,47 × 10⁻¹⁴. Le contrôle `mesures/pivots.py` effectue 80 résolutions par moteur sur des matrices réelles et complexes de 2 à 257 lignes. Les changements de second membre, la modification d’un coefficient et le retour à l’original donnent un écart relatif maximal de 2,45 × 10⁻¹⁵ sur 13 376 valeurs.

Les [deux nouveaux modèles](physique-044.md) donnent respectivement 0,13533527 et 297,357589 K après 2 s. Les erreurs maximales sur les 2 001 échantillons de chaque modèle sont inférieures à 1,49 × 10⁻⁸ et 7,44 × 10⁻⁸ K sur Windows. Ce contrôle par solutions analytiques est distinct du corpus MATLAB. Il ne valide pas les réseaux Simscape généraux.

Sur les 48 exemples .m lus isolément, les 43 réussites et les cinq erreurs sont identiques avant et après formatage. Les essais de projet vérifient séparément `measure.m`, `calibration.m` avec la classe `Capteur`, `portable.m` et `Amplifier.m` avec leurs dépendances.

### Comparaison avec la 0.43.0

[Paire 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50062405336) · [Paire 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50062426045) · [Paire 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50062447027) · [Paire 4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50062469717) · [Paire 5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50062502477)

Les deux VSIX de chaque paire partagent le même hôte Linux. Le [banc général](bench-037.cjs) alterne leur ordre et contrôle les résultats. Le [banc des petits appels](bench-small-042.cjs) varie les entrées, contrôle les résultats intermédiaires et vérifie le MAT final. Il mesure 301 appels par cas après 40 appels de chauffe. La colonne des gains compte les campagnes où la médiane de la 0.44.0 est plus basse. Chaque durée est la médiane des cinq médianes en millisecondes. Les facteurs sont les médianes des cinq rapports 0.43.0 / 0.44.0 au percentile indiqué. Au-dessus de 1, la 0.44.0 est plus rapide. Les rapports et les durées sont agrégés séparément.

| Calcul | 0.43.0 (ms) | 0.44.0 (ms) | Facteur p50 | Facteur p95 | Gains |
|---|---:|---:|---:|---:|---:|
| WASM · 1 calcul | 0,0236 | 0,0239 | 0,990 | 1,030 | 1/5 |
| WASM · 3 scripts | 0,0609 | 0,0616 | 0,999 | 1,034 | 2/5 |
| WASM · 16 scripts | 0,0845 | 0,0848 | 1,005 | 1,008 | 4/5 |
| WASM · 32 scripts | 0,0899 | 0,0875 | 1,012 | 0,966 | 3/5 |
| WASM · Constante identique | 0,0084 | 0,0073 | 1,131 | 0,989 | 4/5 |
| WASM · Affectation variable | 0,0169 | 0,0174 | 0,961 | 0,873 | 1/5 |
| WASM · Trajectoire 3D | 0,3728 | 0,3213 | 1,081 | 0,374 | 5/5 |
| WASM · Deux calculs et affichage | 0,0773 | 0,0779 | 0,993 | 0,964 | 2/5 |
| WASM · Résolution 48 × 48 | 0,1686 | 0,1143 | 1,475 | 1,403 | 5/5 |
| WASM · SVD constante | 0,0903 | 0,0919 | 0,974 | 1,097 | 1/5 |
| WASM · SVD variable | 0,3496 | 0,2998 | 1,122 | 0,999 | 5/5 |
| WASM · FFT 8 192 | 0,2512 | 0,2451 | 0,988 | 0,980 | 1/5 |
| WASM · FFT première | 0,1672 | 0,1651 | 0,995 | 1,247 | 2/5 |
| WASM · Trace courte | 0,2589 | 0,2469 | 0,999 | 0,397 | 1/5 |
| WASM · Démarrage | 28,9396 | 29,0736 | 1,002 | 0,999 | 3/5 |
| Natif · 1 calcul | 0,1065 | 0,1142 | 1,004 | 0,978 | 3/5 |
| Natif · 3 scripts | 0,0945 | 0,0945 | 0,986 | 0,975 | 1/5 |
| Natif · 16 scripts | 0,0937 | 0,0970 | 0,983 | 1,051 | 1/5 |
| Natif · 32 scripts | 0,1124 | 0,1061 | 0,995 | 0,994 | 2/5 |
| Natif · Constante identique | 0,0030 | 0,0029 | 1,058 | 1,145 | 5/5 |
| Natif · Affectation variable | 0,1091 | 0,1033 | 1,128 | 1,042 | 4/5 |
| Natif · Trajectoire 3D | 0,5832 | 0,5903 | 0,979 | 3,652 | 1/5 |
| Natif · Deux calculs et affichage | 0,1601 | 0,1442 | 0,942 | 1,041 | 1/5 |
| Natif · Résolution 48 × 48 | 0,2052 | 0,1325 | 1,441 | 1,383 | 5/5 |
| Natif · SVD constante | 0,1396 | 0,1361 | 0,996 | 1,110 | 2/5 |
| Natif · SVD variable | 0,2542 | 0,2449 | 0,983 | 0,967 | 2/5 |
| Natif · FFT 8 192 | 0,2302 | 0,2264 | 0,999 | 1,121 | 2/5 |
| Natif · FFT première | 0,1300 | 0,1292 | 1,006 | 0,986 | 3/5 |
| Natif · Trace courte | 0,1881 | 0,1787 | 1,017 | 1,041 | 4/5 |
| Natif · Démarrage | 36,3898 | 36,5216 | 0,996 | 0,999 | 1/5 |
| WASM direct · Rampe | 0,6927 | 0,6781 | 1,000 | 1,019 | 2/5 |
| WASM direct · Boîtier | 2,7554 | 2,4464 | 1,126 | 1,223 | 5/5 |
| WASM direct · Croissance | 1,1670 | 1,1713 | 0,996 | 1,019 | 2/5 |
| WASM direct · Joule variable | 0,6158 | 0,6282 | 0,996 | 0,997 | 1/5 |
| WASM direct · feedback | 0,5685 | 0,4794 | 1,180 | 1,137 | 5/5 |
| WASM direct · asservissement | 0,5594 | 0,4667 | 1,217 | 1,246 | 5/5 |
| WASM direct · raide | 0,5393 | 0,4455 | 1,220 | 1,103 | 5/5 |

Le tableau des petits calculs du rapport divise les durées affichées. Le tableau ci-dessus agrège les rapports par paire. Sur les 28 scénarios généraux, 16 facteurs médians dépassent 1 en portable et 14 en natif. Les différences proches de 1 peuvent relever de la dispersion des mesures. Le maximum de mémoire résidente médian du processus de test passe de 88 876 à 88 944 Kio en portable et de 70 452 à 70 472 Kio en natif.

**Résolution.** Sur les cinq paires, le système dense 48 × 48 avec second membre variable progresse dans les deux moteurs, en médiane et en tendance au p95. Les trois systèmes linéaires du [banc raide](bench-stiff.cjs) progressent également sur chaque paire en médiane. Le cas `raide` qui avait reculé en 0.43.0 atteint un facteur médian de 1,220. Les deux exemples non linéaires restent proches de la version précédente, avec des facteurs de 0,996.

**SVD.** Avec entrée variable de taille 40 × 40, les cinq médianes portables progressent. Le rapport au p95 est de 0,999. Sur le [test de modification d’un coefficient en 64 × 64](bench-svd-cache.cjs), les facteurs portables sont de 1,114 en médiane et 1,107 au p95. Le plus grand écart absolu mesuré entre les spectres des deux versions sur ce banc est de 4,62 × 10⁻¹⁴. La [procédure](rust.md) exige l’identité binaire du reste de l’espace de travail. En natif, le scénario variable 40 × 40 recule légèrement (0,983), tout comme la SVD constante en portable (0,974).

**Autres reculs.** L’affectation variable isolée en portable recule sur quatre paires. Le gain sur le changement de type de calcul ne se généralise donc pas à tous les petits appels. Le p95 de la trajectoire 3D en natif progresse avec un facteur de 3,652 mais celui de la galerie native se dégrade (0,292), de même que celui de la trajectoire portable (0,374). Ces coûts précèdent la soumission des sommets à WebGL.

### Passage aux matrices et résolution dense

Le [banc de transition](bench-handoff-044.cjs) efface la session portable, alterne l’ordre des deux versions et exécute 1, 3, 8 ou 16 affectations avant de créer et sommer un vecteur. Il relève séparément le temps total, la première commande matricielle et une seconde lecture. La sauvegarde MAT et les contrôles de somme sont hors chronométrage. La première commande matricielle est comprise dans le total. Chaque campagne utilise 12 passages de chauffe et 101 mesures.

| Affectations et phase | 0.43.0 (ms) | 0.44.0 (ms) | Facteur p50 | Facteur p95 | Gains |
|---|---:|---:|---:|---:|---:|
| 1 · total | 0,7326 | 0,1914 | 3,828 | 11,059 | 5/5 |
| 1 · matrice | 0,2496 | 0,1384 | 1,751 | 2,829 | 5/5 |
| 1 · lecture suivante | 0,0591 | 0,0572 | 0,985 | 1,002 | 2/5 |
| 3 · total | 0,6970 | 0,1764 | 3,951 | 12,067 | 5/5 |
| 3 · matrice | 0,2184 | 0,1202 | 1,774 | 1,788 | 5/5 |
| 3 · lecture suivante | 0,0545 | 0,0572 | 0,974 | 0,952 | 2/5 |
| 8 · total | 0,7566 | 0,2169 | 3,488 | 12,156 | 5/5 |
| 8 · matrice | 0,2398 | 0,1341 | 1,803 | 2,308 | 5/5 |
| 8 · lecture suivante | 0,0596 | 0,0592 | 1,006 | 1,035 | 3/5 |
| 16 · total | 0,7489 | 0,2591 | 2,890 | 9,964 | 5/5 |
| 16 · matrice | 0,1850 | 0,1185 | 1,654 | 2,031 | 5/5 |
| 16 · lecture suivante | 0,0454 | 0,0533 | 0,934 | 0,882 | 1/5 |

La réutilisation de l’instance WebAssembly et le transfert groupé réduisent le coût de la transition dans les cinq campagnes pour les quatre longueurs de séquence. Avec une affectation, le facteur médian atteint 3,828 sur le parcours entier et 1,752 sur la seule commande matricielle. La lecture suivante varie peu, avec un recul plus visible après 16 affectations.

Sous Windows, le dernier contrôle après fermeture des profils VS Code passe de 1,2494 à 0,5100 ms pour une affectation suivie d’une matrice. Les essais locaux précédents étaient très dispersés. Le ZIP conserve les trois relevés dans `mesures/handoff.json`, `handoff-repeat.json` et `handoff-isolated.json`. Le contrôle de session vérifie aussi 423 commandes et 18 sauvegardes MAT au passage des limites du chemin scalaire.

Le banc direct du ZIP (`mesures/kernel.cjs`) compare les modules portables de trois versions en ordre cyclique sur 501 mesures après 60 passages. Les médianes de résolution dense sont de 0,1423, 0,1476 et 0,0808 ms en 0.42, 0.43 et 0.44. La SVD variable passe de 0,3328 à 0,2991 ms entre les deux dernières versions. Une variante de développement utilisant des instructions SIMD explicites pour les réflecteurs n’a pas été retenue. Sur le même essai, elle donnait 0,2687 ms contre 0,2641 ms avec les boucles ordinaires.

### Résultats face à MATLAB R2025b Update 7

Sur l’hôte Linux x64 AMD EPYC 7763, les médianes du moteur Rust seul sont inférieures à celles de MATLAB sur les 16 scénarios. Le worker portable et le mode automatique obtiennent chacun 14 cas sur 16 et le natif 13. En automatique, les exceptions sont la SVD constante et le calcul vectoriel. Au p95, l’automatique est devant dans 11 cas sur 16. Le sous-ensemble historique de sept cas donne 7/7 pour Rust seul et 6/7 en automatique en médiane.

| Worker Linux | À froid p50 / p95 (ms) | À chaud p50 / p95 (ms) |
|---|---:|---:|
| Portable | 44,26 / 61,74 | 0,071 / 0,130 |
| Natif | 37,73 / 41,10 | 0,167 / 0,358 |
| Automatique | 45,38 / 59,12 | 0,080 / 0,154 |

Le [protocole](../test/perf/worker.cjs) mesure 11 créations de worker avec première commande et 31 calculs à chaud après cinq passages. Les calculs répétés peuvent utiliser les caches. Les chronométrages excluent l’ouverture de VS Code et le dessin. Les résultats décrivent cette machine et ce corpus.

### Figures et visionneuse

Le [banc GPU](gpu-044.md) confirme sur le VSIX portable les volumes de 63 339 octets pour la grille régulière de 129 × 161 sommets et 230 400 octets pour le nuage de 32 768 points. Les mesures Chromium sur Intel avec relecture d’un pixel donnent des médianes de 7,4 ms pour le maillage et de 5,3 ms pour la surface. La surface prend 265,5 ms sous SwiftShader en WebGL et 72,7 ms en Canvas.

Le contrôle complémentaire dans VS Code 1.150 sous Windows identifie Intel Arc 140V via Direct3D 11. Le panneau mesure 812 × 472 pixels CSS pour un tampon de 1 624 × 944 pixels. Après cinq rotations de chauffe, la médiane des 31 délais entre la flèche droite et le rappel d’animation suivant atteint 6,9 ms en WebGL pour le maillage et la surface. Les p95 sont de 7,2 et 7,35 ms. La forte charge de la machine affecte les mesures locales, en particulier Canvas. Ce protocole ne mesure pas directement le temps d’exécution du GPU. Les deux modes et les valeurs brutes figurent dans `mesures/vscode-gpu.json`.

Le test de rotation par défaut charge les deux visionneuses sur les mêmes données, séparément du test WebGL. En portable, les médianes de la trajectoire et de la surface passent respectivement de 22,9 à 23,8 ms et de 17,6 à 18,2 ms. En natif, elles passent de 18,3 à 19,2 ms et de 19,3 à 20,7 ms. La baisse du volume initial transmis à WebGL ne s’accompagne donc pas d’une accélération générale du dessin.

Pour reconstruire le rapport hors ligne, fournir au [générateur](report-044.py) le dossier de référence avec les relevés locaux et cinq arguments `identifiant=dossier` dans l’ordre des campagnes. Chaque dossier doit contenir l’artefact de la paire correspondante. Le ZIP local contient le rapport autonome, les séries et les contrôles complémentaires.

## Version 0.43.0 du 17 décembre 2026

[Rapport interactif](performances-0.43.0.html) · [Données complètes](benchmark-0.43.0.json) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50053604604) · [Compilation des six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50053604621)

### Contrôle des résultats

Les quatre configurations Linux x64 (Rust, worker portable, natif et automatique) passent chacune 306 contrôles sur 88 892 valeurs. Le [scénario de réorganisation](../test/parity/orientations.m) ajoute 22 sorties et 320 valeurs sans écart avec MATLAB. [NumPy](../test/parity/check_orientations.py) vérifie séparément leurs valeurs et dimensions. Les 16 scénarios de performance contrôlent en plus 149 800 valeurs finales par configuration.

Sous Windows, les trois modes des VSIX passent le même corpus sur les sources originales et formatées avec des rapports identiques. Les 284 sorties communes à la 0.42.0 conservent leurs dimensions et écarts maximaux. Les essais du ZIP comprennent aussi 423 commandes et 18 instantanés MAT comparés avec la 0.42.0, y compris au-delà de 16 variables et lors du passage aux matrices. Les comparaisons SciPy et NumPy couvrent notamment 48 matrices avant et après perturbation, soit 5 120 valeurs par moteur pour les spectres et les normes.

### Comparaison avec la 0.42.0

[Paire 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50054945842) · [Paire 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50054964593) · [Paire 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50054981575) · [Paire 4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50055001361) · [Paire 5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50055022598)

Les deux VSIX de chaque paire partagent le même hôte Linux. Le [banc général](bench-037.cjs) alterne leur ordre et contrôle les résultats. Le [banc des petits appels](bench-small-042.cjs) varie les entrées, contrôle les résultats intermédiaires et vérifie le MAT final. Il mesure 301 appels par cas après 40 appels de chauffe. La colonne des gains compte les campagnes où la médiane de la 0.43.0 est plus basse. Chaque durée est la médiane des cinq médianes en millisecondes. Les facteurs sont les médianes des cinq rapports 0.42.0 / 0.43.0 au percentile indiqué. Au-dessus de 1, la 0.43.0 est plus rapide. Les rapports et les durées sont agrégés séparément.

| Calcul | 0.42.0 (ms) | 0.43.0 (ms) | Facteur p50 | Facteur p95 | Gains |
|---|---:|---:|---:|---:|---:|
| WASM · 1 calcul | 0,0424 | 0,0180 | 2,493 | 2,273 | 5/5 |
| WASM · 3 scripts | 0,0412 | 0,0419 | 0,972 | 0,944 | 1/5 |
| WASM · 16 scripts | 0,0550 | 0,0555 | 0,992 | 0,996 | 2/5 |
| WASM · 32 scripts | 0,0692 | 0,0728 | 1,004 | 0,978 | 3/5 |
| WASM · Constante identique | 0,0029 | 0,0043 | 0,780 | 1,048 | 0/5 |
| WASM · Affectation variable | 0,0469 | 0,0156 | 2,742 | 2,410 | 5/5 |
| WASM · Trajectoire 3D | 0,3564 | 0,2945 | 1,435 | 1,402 | 5/5 |
| WASM · Deux calculs et affichage | 0,0635 | 0,0510 | 1,111 | 1,057 | 5/5 |
| WASM · Résolution 48 × 48 | 0,1179 | 0,1310 | 0,899 | 1,091 | 1/5 |
| WASM · SVD constante | 0,0731 | 0,0647 | 1,103 | 1,297 | 5/5 |
| WASM · SVD variable | 0,2470 | 0,2404 | 1,038 | 0,859 | 4/5 |
| WASM · FFT 8 192 | 0,1664 | 0,1685 | 1,003 | 1,105 | 3/5 |
| WASM · FFT première | 0,1336 | 0,1368 | 1,011 | 1,975 | 3/5 |
| WASM · Trace courte | 0,1928 | 0,1614 | 1,035 | 0,500 | 4/5 |
| WASM · Démarrage | 23,0240 | 23,1087 | 1,001 | 1,005 | 3/5 |
| Natif · 1 calcul | 0,0849 | 0,0857 | 0,991 | 1,016 | 2/5 |
| Natif · 3 scripts | 0,0784 | 0,0792 | 0,972 | 1,047 | 2/5 |
| Natif · 16 scripts | 0,0829 | 0,0849 | 0,976 | 0,961 | 1/5 |
| Natif · 32 scripts | 0,0790 | 0,0815 | 0,972 | 0,963 | 2/5 |
| Natif · Constante identique | 0,0024 | 0,0027 | 0,862 | 0,648 | 0/5 |
| Natif · Affectation variable | 0,1046 | 0,0983 | 1,023 | 1,066 | 3/5 |
| Natif · Trajectoire 3D | 0,5814 | 0,5428 | 1,061 | 0,252 | 3/5 |
| Natif · Deux calculs et affichage | 0,0860 | 0,0940 | 1,038 | 1,084 | 3/5 |
| Natif · Résolution 48 × 48 | 0,1442 | 0,1507 | 0,957 | 0,971 | 2/5 |
| Natif · SVD constante | 0,1054 | 0,0968 | 1,086 | 1,251 | 4/5 |
| Natif · SVD variable | 0,1854 | 0,1992 | 1,035 | 0,918 | 3/5 |
| Natif · FFT 8 192 | 0,1805 | 0,1770 | 1,022 | 1,081 | 5/5 |
| Natif · FFT première | 0,1207 | 0,1167 | 1,040 | 0,951 | 4/5 |
| Natif · Trace courte | 0,1477 | 0,1499 | 0,978 | 1,039 | 1/5 |
| Natif · Démarrage | 29,8029 | 29,6907 | 1,001 | 1,008 | 3/5 |
| WASM direct · Rampe | 0,7188 | 0,6115 | 1,020 | 1,007 | 3/5 |
| WASM direct · Boîtier | 2,1101 | 2,1510 | 0,988 | 0,985 | 2/5 |
| WASM direct · Croissance | 2,3256 | 0,8861 | 2,710 | 2,351 | 5/5 |
| WASM direct · Joule variable | 1,1624 | 0,4604 | 2,558 | 2,416 | 5/5 |

Le tableau des petits calculs du rapport divise les durées affichées. Le tableau ci-dessus agrège les rapports par paire. Sur les 28 scénarios généraux, 23 facteurs médians dépassent 1 en portable et 20 en natif. Certains écarts sont minimes. Le maximum de mémoire résidente médian du processus de test passe de 89 432 à 89 052 Kio en portable et de 70 352 à 70 436 Kio en natif.

**SVD.** Les cinq paires portables confirment le redressement du cas constant. La [préparation des entrées](rust.md) réutilise le produit élément par élément sous condition d’identité des deux opérandes. Le script variable change une phase à chaque appel et son p95 augmente malgré une amélioration modeste de la médiane des rapports. Le banc direct Windows du ZIP (`mesures/kernel.cjs` et `kernel.json`) alterne les modules portables de trois versions pendant 60 passages de chauffe et 501 mesures, avec comparaison des réponses et de la sauvegarde MAT. Sur le cas constant, la médiane passe de 0,0354 ms en 0.41.0 à 0,0366 en 0.42.0 puis 0,0256 en 0.43.0. Sur le cas variable elle passe de 0,3361 à 0,3366 puis 0,3327 ms. Ces mesures excluent le worker.

**Petits calculs.** Le calcul isolé `x=i/8` avec affichage, où le banc injecte une nouvelle valeur à chaque passage, gagne en médiane et au p95 en portable sur cinq paires. Les lots de 3 à 32 scripts passent toujours par le worker. L’affectation identique `x=7;` déjà mise en cache recule sur toutes les paires dans les deux modes. Sur Windows, le test local `latency.json` a été exécuté pendant les tests d’interface. Son cas `tiny` passe de 0,2932 à 0,0621 ms, avec un p95 de 2,0856 puis 0,2827 ms. La forte dispersion interdit d’extrapoler ce rapport aux autres machines.

**Passage aux matrices.** Sur Windows, le test complémentaire `mesures/handoff.cjs` du ZIP vide la session, exécute 1, 3, 8 ou 16 affectations puis crée et additionne un vecteur de 16 valeurs. Il alterne les deux versions sur 12 passages de chauffe et 101 mesures, vérifie la somme et compare les MAT après chaque paire. Le chronomètre exclut l’effacement et la vérification. Avec une seule affectation, le temps total médian passe de 0,3179 à 1,1856 ms. Avec 16, il passe de 1,2941 à 0,9818 ms, mais le p95 augmente de 2,7538 à 4,6577 ms. Le premier appel après effacement instancie le moteur local et la première matrice entraîne le transfert de session. Ces coûts peuvent annuler le gain sur les scalaires.

Quand les commandes sont déjà connues, les extensions clientes peuvent les grouper avec `evaluateSequence`. Le test Windows distinct `mesures/mixed.cjs` compare ce chemin et les appels successifs en 0.43.0. Pour une affectation suivie du vecteur, la médiane passe de 1,0218 à 0,1259 ms et le p95 de 6,1990 à 1,0929 ms. Le test vérifie les mêmes sommes et les mêmes MAT. Ces chiffres locaux sont sensibles à la charge de la machine.

**Exemples.** Le contrôle avant et après formatage donne 42 succès et cinq erreurs identiques sur les 47 fichiers lus isolément. L’exécution avec dépendances vérifie séparément `measure.m`, `calibration.m` avec la classe `Capteur`, `portable.m` et `Amplifier.m`. La comparaison isolée ne suffit donc pas pour évaluer un projet multifichier.

**Solveurs.** Le [banc non linéaire](bench-nonlinear-043.cjs) contrôle la croissance logistique contre la solution exacte et la température contre une intégration RK4 indépendante. Les 4 002 sorties précèdent les 51 chronométrages par modèle, après 11 passages de chauffe. Les deux modèles progressent sur les cinq paires. Sur Windows, les moteurs portable et natif ont donné des erreurs absolues maximales respectives de 1,69 × 10⁻⁸ ou moins pour la croissance et 4,30 × 10⁻⁸ ou moins pour la température. Ces contrôles s’ajoutent aux 48 013 valeurs du [banc à entrées variables](bench-forced-042.cjs). Ils ne valident pas la parité générale avec Simscape.

**Autres reculs.** La résolution 48 × 48 perd en médiane sur quatre paires portables. La mesure directe Windows donne pourtant 0,1651 puis 0,1610 ms. Il reste à isoler l’origine de cet écart Linux. Le cas raide historique `raide` perd dans les cinq campagnes directes (facteur médian 0,980). Le p95 de la trajectoire 3D progresse en portable, mais augmente fortement en natif (facteur 0,252), hors dessin. Les [mesures GPU](gpu-043.md) isolent l’envoi à WebGL et la rotation.

### Comparaison à MATLAB R2025b

Sur l’hôte AMD EPYC 7763 de ce seul essai, Rust seul obtient une médiane inférieure à MATLAB dans 16 cas sur 16 et le worker automatique dans 14 cas sur 16. Les exceptions en automatique sont la SVD constante et le scénario vectoriel. Sur le sous-ensemble historique de sept cas, les comptes sont 7 et 6. Au p95, l’automatique est devant dans 12 des 16 cas. Les chronométrages incluent le coût du script et peuvent bénéficier du cache. Les tests de worker excluent l’ouverture de VS Code et l’affichage des figures.

| Worker Linux | À froid p50 / p95 (ms) | À chaud p50 / p95 (ms) |
|---|---:|---:|
| Portable | 46,32 / 57,76 | 0,097 / 0,133 |
| Natif | 34,72 / 37,79 | 0,173 / 0,372 |
| Automatique | 43,99 / 56,22 | 0,103 / 0,137 |

Le démarrage inclut la création du worker et le premier calcul, sur 11 essais. Les appels à chaud utilisent 31 mesures après cinq passages. Le [protocole worker](../test/perf/worker.cjs) contourne le chemin scalaire de l’hôte, évalué séparément ci-dessus. Le [générateur du rapport](report-043.py) utilise le dossier des références et des relevés locaux puis les cinq arguments `identifiant=dossier` dans l’ordre des paires.

## Version 0.42.0 du 17 décembre 2026

[Rapport interactif](performances-0.42.0.html) · [Données complètes](benchmark-0.42.0.json) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50045099317) · [Compilation des six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50045099319)

### Contrôle des résultats

Les quatre configurations Linux x64 (Rust seul, worker portable, natif et automatique) passent chacune 284 contrôles sur 88 572 valeurs. Le scénario [systèmes linéaires](../test/parity/systems.m) ajoute 17 sorties et 98 valeurs. Il fait aussi l’objet d’un [contrôle SciPy et NumPy](../test/parity/check_systems.py). Les 16 scénarios de performance contrôlent séparément 149 800 valeurs finales.

Sous Windows, les VSIX portable et Windows x64 passent les mêmes contrôles sur les scripts originaux puis formatés. Les rapports avant et après formatage sont identiques dans chacun des trois modes. Les 267 résultats communs à la 0.41.0 conservent leurs dimensions et écarts maximaux. Les [tests du tube et de la rampe](physique-042.md) reposent sur des solutions analytiques, hors du décompte MATLAB. Pour chaque moteur, le contrôle des exemples vérifie 4 002 températures et flux avec TR-BDF2 et 6 006 positions et vitesses en mode fixe, adaptatif et raide.

La compilation finale passe 258 tests Rust dans la CI. Le portable passe 57 tests du worker et en ignore trois qui requièrent un exécutable. Chaque plateforme native en passe 60. L’installation dans VS Code 1.150.0 a été vérifiée sous Windows x64, en portable, en sélection automatique avec exécutable et en mode natif forcé. Sur Linux et macOS, les tests portent sur le contenu extrait des VSIX.

Les contrôles indépendants sur chaque moteur vérifient 40 986 valeurs scientifiques, 5 120 valeurs de spectres et 926 952 valeurs sur le banc de FFT de tailles premières. Le test du formateur passe 46 fichiers d’exemple deux fois. 41 sont exécutables seuls et cinq conservent leur erreur en exécution isolée. `measure.m`, `calibration.m` et `portable.m` requièrent leurs dépendances de projet. `Capteur.m` et `Amplifier.m` définissent des classes. Le test de l’application `Amplifier.m` passe dans la visionneuse.

### Comparaison avec la 0.41.0

[Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50046358322) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50046375466) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50046392634) · [Campagne 4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50046410167) · [Campagne 5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50046427090)

Les deux VSIX de chaque paire partagent le même hôte Linux. Le [banc général](bench-037.cjs) alterne leur ordre et contrôle les résultats. Le [banc des petits appels](bench-small-042.cjs) varie les entrées, contrôle les résultats intermédiaires et vérifie le MAT final. Il mesure 301 appels par cas après 40 appels de chauffe. La colonne des gains compte les campagnes où la médiane de la 0.42.0 est plus basse. Chaque durée est la médiane des cinq médianes en millisecondes. Les facteurs sont les médianes des cinq rapports 0.41.0 / 0.42.0 au percentile indiqué. Au-dessus de 1, la 0.42.0 est plus rapide. Les rapports et les durées sont agrégés séparément.

| Calcul | 0.41.0 (ms) | 0.42.0 (ms) | Facteur p50 | Facteur p95 | Gains |
|---|---:|---:|---:|---:|---:|
| WASM · 1 calcul | 0,0711 | 0,0655 | 1,026 | 0,879 | 5/5 |
| WASM · 3 scripts | 0,0761 | 0,0522 | 1,343 | 1,477 | 5/5 |
| WASM · 16 scripts | 0,1063 | 0,0721 | 1,453 | 1,501 | 5/5 |
| WASM · 32 scripts | 0,1225 | 0,0866 | 1,412 | 1,370 | 5/5 |
| WASM · Deux calculs et affichage | 0,0858 | 0,0792 | 1,078 | 0,688 | 5/5 |
| WASM · Résolution 48 × 48 | 0,4325 | 0,1478 | 2,786 | 2,733 | 5/5 |
| WASM · SVD constante | 0,0863 | 0,0873 | 0,912 | 0,949 | 0/5 |
| WASM · SVD variable | 0,2765 | 0,2820 | 0,992 | 1,008 | 2/5 |
| WASM · FFT 8 192 | 0,1571 | 0,1525 | 1,050 | 1,077 | 5/5 |
| WASM · FFT de taille première | 0,1331 | 0,1369 | 0,960 | 0,697 | 2/5 |
| WASM · Trace courte | 0,1673 | 0,1757 | 1,075 | 0,730 | 4/5 |
| WASM · Démarrage | 23,0516 | 23,1518 | 0,996 | 1,015 | 1/5 |
| Natif · 1 calcul | 0,1165 | 0,1131 | 1,002 | 1,011 | 3/5 |
| Natif · 3 scripts | 0,1125 | 0,0985 | 1,142 | 1,177 | 5/5 |
| Natif · 16 scripts | 0,1270 | 0,1085 | 1,171 | 1,223 | 5/5 |
| Natif · 32 scripts | 0,1471 | 0,1106 | 1,303 | 1,315 | 5/5 |
| Natif · Deux calculs et affichage | 0,1371 | 0,1364 | 0,994 | 0,947 | 2/5 |
| Natif · Résolution 48 × 48 | 0,3729 | 0,1743 | 1,942 | 1,958 | 5/5 |
| Natif · SVD constante | 0,1344 | 0,1321 | 0,975 | 0,964 | 2/5 |
| Natif · SVD variable | 0,2107 | 0,2128 | 0,990 | 0,966 | 2/5 |
| Natif · FFT 8 192 | 0,1715 | 0,1767 | 0,998 | 0,992 | 1/5 |
| Natif · FFT de taille première | 0,1469 | 0,1270 | 0,986 | 1,014 | 2/5 |
| Natif · Trace courte | 0,1794 | 0,1955 | 1,008 | 1,029 | 3/5 |
| Natif · Démarrage | 32,0412 | 31,9927 | 0,997 | 1,002 | 2/5 |
| WASM direct · Rampe | 2,3898 | 0,5096 | 4,704 | 5,148 | 5/5 |
| WASM direct · Boîtier | 4,1817 | 2,2678 | 1,877 | 1,932 | 5/5 |

Le tableau interactif des petits calculs divise les deux durées affichées. Le tableau ci-dessus donne la médiane des rapports par paire, pour limiter l’effet des différences de machines. Sur les 28 scénarios généraux, 20 facteurs médians dépassent 1 en portable et 16 en natif. Certains écarts sont minimes. Le rapport permet de consulter chaque campagne séparément.

Les mesures Windows prises pendant les autres tests sont plus dispersées que les campagnes Linux. Dans `mesures/latency.json`, le cas `tiny` passe de 0,1302 à 0,1574 ms en médiane et de 2,745 à 3,265 ms au p95. L’essai Windows ne confirme donc pas un gain général sur les appels isolés.

La résolution 48 × 48 et les lots de 3 à 32 scripts progressent sur les cinq machines, dans les deux moteurs. La [rampe et le modèle électrothermique](bench-forced-042.cjs) bénéficient respectivement du calcul des entrées aux étapes du solveur et du réemploi des factorisations. Le banc direct contrôle 48 013 valeurs avant chronométrage. Les trois tests historiques de systèmes raides restent proches de la 0.41.0 en médiane (facteurs de 0,993 à 1,008).

**Régressions à suivre.** La SVD constante perd sur les cinq paires WebAssembly. Le facteur 0,912 correspond à environ 9,6 % de temps supplémentaire. La SVD variable reste proche de 1. Le p95 augmente sur le calcul isolé, sur la FFT de taille première et surtout sur la trajectoire 3D portable (`space`, facteur 0,175). Les temps extrêmes de ce dernier scénario dépendent du transfert et du traitement de la réponse, hors dessin. En natif, la galerie recule en médiane (0,943). Le maximum de mémoire résidente médian du processus de test passe de 89 020 à 89 184 Kio en portable et de 70 476 à 70 444 Kio en natif.

### Correction vérifiée sur trois versions

Le [premier paquet](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50039831578) ralentissait le système dense 48 × 48 dans chacune des cinq campagnes, avec un facteur médian de 0,913 en portable et 0,945 en natif. La SVD constante reculait également en portable (0,938). Les [échantillons des cinq calculs suivis](benchmark-0.42.0-control.json) conservent cette première mesure. Le [correctif](rust.md#correction-de-la-résolution-dense) change le parcours des coefficients et la lecture du cache.

Sous Windows, le contrôle direct des modules extraits des VSIX vérifie les réponses et le MAT final à contenu identique. Pour chaque cas, les trois modules passent dans un ordre cyclique, avec 60 tours de chauffe puis 501 mesures. La médiane de résolution passe de 0,4925 ms en 0.41.0 à 0,5577 ms sur le premier paquet puis 0,1864 ms sur le paquet corrigé. Les p95 sont respectivement de 2,3471, 2,9928 et 1,0412 ms. La SVD constante reste autour de 0,030 ms sur cet essai local. Cette mesure exclut les messages du worker. Le ZIP contient `mesures/kernel.cjs` et `kernel.json`. Le fichier `kernel-local.json` provient d’un essai séparé avec compilation Windows locale du module SIMD.

### MATLAB et coûts de communication

Sur l’hôte Linux AMD EPYC 9V74, MATLAB R2025b Update 7 sert de référence. Sur les sept scripts historiques, Rust seul est plus rapide en médiane et au p95 sur sept, le worker automatique sur cinq en médiane et trois au p95. Sur les seize cas, les résultats sont de 16 et 16 pour Rust seul, 14 et 6 pour le worker portable, 13 et 11 pour le natif et 13 et 11 en automatique. Les médianes automatiques restent derrière MATLAB pour la FFT de 8 192 points, la SVD constante et le calcul vectoriel. La politique de sélection reste celle de la 0.41.0.

En mode automatique, le premier appel prend 50,78 ms en médiane et 66,06 ms au p95. À chaud, ces temps sont de 0,0686 et 0,1144 ms. Les résultats à froid en portable sont de 46,77 et 56,39 ms et en natif de 34,00 et 37,71 ms. À chaud, le portable atteint 0,0636 et 0,1275 ms et le natif 0,1629 et 0,3363 ms.

La simulation emploie un modèle déjà analysé dans les workers et comprend la préparation Simulink côté MATLAB. Le banc de calcul exclut l’interface et le dessin. Les résultats d’un passage sur cet hôte ne prédisent ni la rapidité sur un autre matériel, ni les performances de toutes les applications MATLAB.

### Rendu et vérifications manuelles reproductibles

Le [banc graphique](gpu-042.md) compare Canvas et WebGL 2 sur le même moteur de rendu sous Chromium. Sur la grille de 129 × 161 sommets, la surface passe de 72,5 à 5,7 ms avec le GPU Intel. En rendu logiciel, elle passe de 74,9 à 244,3 ms. Les différences de transparence aux jonctions restent visibles. WebGL 2 reste optionnel.

Le contrôle supplémentaire dans VS Code 1.150.0 utilise un profil Windows isolé avec accélération par défaut. Les deux grilles activent bien l’Intel Arc 140V via Direct3D 11. Le [protocole GPU](gpu-042.md) distingue cette mesure de la rotation Canvas des profils sans accélération et du banc Chromium avec relecture de pixel.

### Reproduire

1. Télécharger l’artefact de la référence et les cinq artefacts de comparaison. Extraire chaque campagne dans un dossier distinct.
2. Pour les contrôles d’interface, exécuter les tests [GPU](gpu-042.md), [zoom](../extension/test/zoom.cjs) et [rotation en webview](../extension/test/webview-rotation.cjs) sur les paquets extraits. Dans le ZIP de livraison, les fichiers de mesures Windows sont regroupés sous `mesures/`.
3. Placer `reference.txt`, `webview.json`, `hardware.json`, `gpu.json`, `format.json`, `zoom.json`, `render-old.json` et `render-new.json` à la racine de la référence extraite. Depuis le dépôt, exécuter la commande suivante avec les chemins correspondants.

~~~sh
python docs/report-042.py reference 50046358322=50046358322 50046375466=50046375466 50046392634=50046392634 50046410167=50046410167 50046427090=50046427090
~~~

## Version 0.41.0 du 17 décembre 2026

[Rapport interactif](performances-0.41.0.html) · [Données complètes](benchmark-0.41.0.json) · [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50031453640) · [Compilation des six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50031453668)

### Références et contrôle du choix automatique

Les quatre configurations Linux x64 (Rust seul, worker portable, natif et automatique) passent chacune 267 contrôles sur 88 474 valeurs. Les conversions et les fonctions angulaires ajoutent 26 sorties et 197 valeurs, avec un écart absolu maximal de 1,43 × 10⁻¹⁴ ou moins. Les 16 scénarios de performance contrôlent séparément 149 800 valeurs finales. Les tests de la paroi tabulée et des nouveaux blocs utilisent des [références analytiques](physique-041.md) et des modèles locaux. Ils ne sont pas inclus dans le décompte MATLAB.

Les VSIX Windows et portable passent les mêmes contrôles en WebAssembly, natif et automatique sur les scripts originaux puis formatés. Les rapports avant et après formatage sont identiques dans chacun des trois modes. Les 241 sorties communes à la 0.40.0 conservent leurs dimensions et leurs écarts maximaux en mode forcé. En automatique, les écarts changent pour 17 sorties liées aux normes et SVD avec le nouveau choix de moteur. Ils restent sous 8 × 10⁻¹⁵ pour ces sorties.

Sur le serveur AMD EPYC 9V45 de la comparaison MATLAB, Rust seul et le worker automatique ont une médiane inférieure à MATLAB pour les sept scripts historiques. En automatique, seules trois des sept comparaisons restent favorables au p95. Sur les cas additionnels, le produit vectoriel reste plus lent dans le worker automatique (0,0806 contre 0,0450 ms). La simulation utilise des périmètres différents, dont la préparation du modèle côté Simulink. Le cache favorise les entrées répétées. Ces résultats ne mesurent ni le démarrage de VS Code ni son interface et ne se généralisent pas aux projets complets.

| Worker Linux, en ms | Démarrage et première requête p50 / p95 | Requête à chaud p50 / p95 |
|---|---:|---:|
| WebAssembly | 28,12 / 38,73 | 0,0293 / 0,0429 |
| Natif | 24,40 / 27,53 | 0,0713 / 0,1838 |
| Automatique | 37,08 / 43,75 | 0,0334 / 0,0661 |

### Comparaison appariée avec la 0.40.0

Cinq machines Linux x64, chacune avec les deux versions, et 31 mesures par cas après chauffe. [Protocole](bench-037.cjs) et campagnes [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50032798254), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50032825764), [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50032848071), [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50032874060), [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50032895877). Le banc utilise les adaptateurs de chaque version et les workers extraits. Les contrôles incluent le contenu des espaces de travail. Le tableau donne la médiane des cinq rapports de temps 0.40 / 0.41. Au-dessus de 1, la 0.41 est plus rapide. Toutes les mesures, y compris les résultats défavorables, sont disponibles dans le rapport.

| Scénario | WebAssembly p50 / p95 | Natif p50 / p95 |
|---|---:|---:|
| Affectation variable | 1,010 / 1,071 | 0,996 / 0,973 |
| Petit calcul variable et affichage | 0,961 / 0,975 | 1,002 / 1,046 |
| Séquence de 16 scripts | 0,942 / 0,714 | 1,006 / 1,027 |
| Produit 128 × 128 répété | 1,546 / 1,520 | 1,282 / 1,220 |
| Produit 256 × 256 répété | 1,832 / 2,028 | 1,514 / 1,503 |
| Produit 128 × 128 modifié | 1,170 / 1,144 | 1,148 / 1,075 |
| Puissance 64 × 64 | 1,168 / 1,149 | 1,045 / 1,055 |
| FFT répétée | 1,090 / 1,069 | 0,962 / 1,012 |
| FFT à deux fréquences variables | 1,072 / 0,989 | 1,014 / 0,984 |
| FFT de longueur première | 1,019 / 1,057 | 0,952 / 0,932 |
| SVD variable | 1,001 / 0,996 | 1,012 / 0,999 |
| Résolution répétée | 1,121 / 1,266 | 1,010 / 0,928 |
| Galerie de figures | 0,969 / 0,568 | 0,922 / 0,613 |

Le gain sur les produits répétés inclut la génération de la grille, la trigonométrie et les caches. Il ne chiffre pas la vitesse de multiplication seule. La médiane des pics RSS passe de 88 672 à 88 948 Kio en portable et de 70 476 à 70 400 Kio en natif. Le petit calcul portable recule sur quatre campagnes et la séquence sur cinq. Le p95 de la trace courte portable reste défavorable (facteur 0,325). La galerie native ralentit dans les cinq campagnes. Un seul passage Linux face à MATLAB ne suffit donc pas pour annoncer un gain général.

### Rendu 3D

WebGL 2 utilise SwiftShader dans Chromium sous Windows. Sur 31 rotations du viewer extrait du VSIX, avec lecture d’un pixel, le nuage de 8 192 points passe de 25,4 à 20,4 ms en médiane et de 33,9 à 23,2 ms au p95. La scène de charge de 32 768 points passe de 92,5 à 28,1 ms en médiane. Elle est injectée directement dans le viewer. Depuis un script, le plafond est de 20 000 points. La [procédure](gpu-041.md) décrit les variations, la sonde, la panne simulée et le retour à Canvas. Le GPU physique reste à mesurer. Les mesures de rotation dans VS Code utilisent Canvas.

Dans les profils VS Code, la médiane de rotation Canvas de la courbe 3D passe de 17,2 à 17,5 ms en portable et de 20,0 à 18,1 ms dans le profil Windows. La surface passe respectivement de 19,8 à 18,9 et de 22,2 à 22,8 ms. Le résultat varie donc selon le profil et la scène. Dans la 0.41.0, l’envoi de la figure 3D de 8 192 points en binaire prend 3,75 et 3,68 ms contre 11,37 et 11,43 ms en tableaux JavaScript. Le transport binaire existait déjà en 0.40.0.

### Contrôles sous Windows et reproduction

Sur les deux éditions Windows extraites, un test supplémentaire vérifie les 60 000 coordonnées de `scatter3(t,t,t)` pour `t=1:20000`. À 20 001 points, le script échoue et laisse intacte la dernière valeur valide de `t`. En automatique, la 0.41.0 choisit WebAssembly pour `svd(eye(4))` et `svd(eye(16))`, puis le natif pour 17 et 48 après remise à zéro. La 0.40.0 utilisait systématiquement le natif sur ces cas. Chaque calcul est suivi d’une FFT et d’une relecture de la variable pour vérifier le maintien de la session.

VS Code 1.150.0 a installé les deux éditions dans des dossiers de profil et d’extensions isolés. Le test d’hôte charge le répertoire installé après contrôle de l’empreinte du bundle. Il couvre [l’exécution et la webview](../extension/test/vscode.cjs), [les fichiers et le formatage](../extension/test/open-files.cjs), notamment la sélection, CRLF et l’enregistrement. Le premier essai Windows natif a laissé la sélection formatée après la commande Annuler. Le même test complet a réussi dans un profil neuf. La cause reste indéterminée. Le rapport retient le passage complet pour chaque édition. Les assertions sont à vérifier dans les journaux même si l’hôte indique une sortie normale.

Les essais locaux avec références indépendantes couvrent 40 986 valeurs scientifiques, 48 matrices pour les spectres et 56 scripts FFT de longueur première. Le contrôle de formatage de 44 fichiers d’exemple donne 39 exécutions identiques et cinq erreurs identiques quand les fichiers sont exécutés isolément. Les cas qui nécessitent une classe, une fonction ou un noyau externe sont également exercés avec leur résolution de projet. Le formatage ne rend pas les dépendances facultatives.

Pour les petits calculs Windows, le premier essai apparié de 500 requêtes portables après 50 passages de chauffe donne 0,183 contre 0,0056 ms pour les réglages arithmétiques identiques et silencieux. Le script à coefficients variables suivi d’un affichage passe de 0,154 à 0,214 ms. Les résultats et les sauvegardes MAT sont contrôlés. Les essais locaux concomitants aux compilations présentent de fortes variations de charge. Pour comparer les versions, privilégier les cinq campagnes Linux. Un essai séparé du transfert des séquences sous forme de texte JSON, au lieu du clonage de leur structure, n’a pas donné de gain reproductible. Il reste hors des VSIX.

Pour régénérer le rapport, extraire l’artefact de référence et les cinq artefacts de comparaison. Dans le répertoire de référence, placer le numéro du run MATLAB dans `reference.txt`, les exports `webview.json`, `render-old.json`, `render-new.json`, `zoom.json`, `gpu.json` et `format.json` de la livraison. Exécuter depuis la racine du dépôt la commande suivante en adaptant les chemins.

```sh
python docs/report-041.py ref 50032798254=comparaison-1 50032825764=comparaison-2 50032848071=comparaison-3 50032874060=comparaison-4 50032895877=comparaison-5
```

Les workers extraits ont également exécuté neuf fonctions de [Modern Robotics](https://github.com/NxRLab/ModernRobotics) sur les sources originales et formatées ainsi que cinq fonctions de [Spatial Math](https://github.com/petercorke/spatialmath-matlab) dont les empreintes sont contrôlées. Les résultats de ces cas particuliers ne garantissent pas la compatibilité des bibliothèques complètes. Aucun code de ces bibliothèques n’est incorporé au moteur.

### Suite prioritaire

1. Isoler séparément l’ordonnancement du worker, le coût du lexer et la copie des résultats courts. Répéter les essais de séquences avec des entrées variables sur une machine au repos.
2. Contrôler le seuil des petites décompositions sur matrices rectangulaires, Windows et ARM64. Étudier le p95 des traces courtes, les galeries et les FFT natives de longueur première.
3. Vérifier WebGL 2 sur GPU physique dans VS Code, tester le plafond des tracés côté interpréteur et préciser le diagnostic de dépassement. Étendre ensuite le rendu aux surfaces.
4. Ajouter des références externes pour les blocs Math et Sqrt et pour la conduction tabulée, y compris les limites physiques de la table.

## Version 0.40.0 du 17 décembre 2026

[Rapport interactif hors ligne](performances-0.40.0.html) · [Données et mesures brutes](benchmark-0.40.0.json) · [MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50021925316) · [Six VSIX de 1e6d0d2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50021925410)

### Formatage et équivalence numérique

Les quatre configurations Linux (Rust seul, worker portable, natif et automatique) passent 241 comparaisons sur 88 277 valeurs. Les nouvelles fonctions de calcul différentiel ajoutent 14 sorties et 131 valeurs, toutes sans écart observé. Les 16 cas chronométrés vérifient séparément 149 800 valeurs.

Les VSIX Windows x64 et portable reproduisent les résultats en mode WebAssembly, natif et automatique. Dans chacun des trois modes, les 241 contrôles sur les scripts formatés donnent exactement les mêmes dimensions et écarts maximaux que sur les originaux. Les cas de simulation SLX restent inchangés. Les 227 contrôles communs avec la 0.39.0 sont identiques. Les deux moteurs exécutent aussi neuf fonctions ciblées de Modern Robotics avec les sources originales et formatées, ainsi que cinq fonctions ciblées de Spatial Math. Ces essais ne couvrent pas les bibliothèques complètes.

Le [banc de formatage](bench-format.cjs) mesure la création des éditions de texte hors VS Code sur cinq passages de chauffe et 31 mesures. Il contrôle l’absence de modifications au deuxième passage. Sur le script généré de 10 000 lignes, la médiane des trois médianes passe de 16,50 à 15,44 ms entre le premier prototype et le traitement direct des lignes de fermeture et de branchement. Le dernier essai individuel est moins favorable. Les exemples et les scripts de référence restent entre 1 et 2 ms en médiane. Le rapport détaille le passage médian retenu sur le script généré. La 0.39.0 offrait uniquement l’indentation.

### Rendu des figures agrandies

Le [test de zoom](../extension/test/zoom.cjs) compare les visionneuses extraites des deux VSIX portables dans la même page Chromium. Après agrandissement d’environ 7,29 fois et déplacement horizontal, cinq rotations de chauffe précèdent 31 rotations à ordre alterné. Le canevas mesure 602 × 601 pixels. Les images comparées au cadrage initial, après zoom, sur plusieurs angles et au retour à l’origine sont identiques. Les durées ci-dessous mesurent le traitement du dessin, hors attente de présentation.

| Scène | Médiane 0.39 → 0.40 en ms | p95 0.39 → 0.40 en ms |
|---|---:|---:|
| plot3, 8 192 points | 0,7 → 0,8 | 1,20 → 1,45 |
| scatter3, 8 192 points | 5,7 → 0,7 | 9,30 → 1,70 |
| mesh, grille 81 × 81 | 8,1 → 1,5 | 15,25 → 4,10 |
| surf, grille 81 × 81 | 6,8 → 1,2 | 9,00 → 2,20 |

La réduction du travail dépend de la portion hors écran. Le filtrage a été écarté pour plot3 après observation de différences d’anticrénelage sur le prototype. Le contrôle plot3 est légèrement plus lent sur le dernier passage. Le rapport sépare le zoom des rotations au cadrage initial dans deux profils VS Code 1.150.0 sans accélération graphique.

Dans VS Code, sur le canevas de 391 × 267 pixels CSS, la rotation de surface passe de 18,5 à 17,5 ms dans le profil portable et de 22,5 à 21,9 ms dans le profil Windows automatique. La rotation de l’hélice passe de 15,6 à 16,4 ms et de 14,9 à 15,4 ms respectivement. Ces mesures incluent l’attente du rappel d’animation. Dans Chromium, pour la trajectoire à deux rappels, la médiane varie peu mais le p95 passe de 44,15 à 93,55 ms. La charge de la machine et la synchronisation du navigateur influencent ce résultat.

### Calculs et latence

Sur l’AMD EPYC 7763 du banc MATLAB, Rust seul devance MATLAB en médiane sur les sept scripts historiques. Le worker automatique en devance quatre. Il reste derrière sur la puissance (0,251 contre 0,179 ms), la FFT (0,329 contre 0,318 ms) et la SVD (0,199 contre 0,167 ms). Le produit vectoriel du banc élargi reste défavorable. L’interface de VS Code est exclue de ces scores. Le processeur diffère de la référence MATLAB de la version précédente.

| Linux x64 | À froid p50 / p95 en ms | À chaud p50 / p95 en ms |
|---|---:|---:|
| Portable | 41,62 / 55,06 | 0,0726 / 0,1167 |
| Natif | 34,35 / 36,40 | 0,1775 / 0,3096 |
| Automatique | 46,20 / 58,93 | 0,0765 / 0,1558 |

Les cinq campagnes Linux ([1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50023160815) · [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50023180643) · [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50023199436) · [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50023219349) · [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50023239451)) opposent chaque fois la 0.39.0 et la 0.40.0 sur la même machine. Le rapport donne la médiane des rapports de temps 0.39/0.40 par paire. Les médianes de temps calculées séparément ne donnent pas nécessairement le même quotient.

- En portable, l’affectation avec 66 variables gagne un facteur médian de 1,095. Le petit script avec affichage recule sur quatre campagnes sur cinq, avec un facteur de 0,845 en médiane et 0,393 au p95. Le produit 256 × 256 recule sur cinq campagnes sur cinq (0,907), ainsi que la résolution répétée (0,877). L’affectation scalaire variable s’améliore sur cinq campagnes sur cinq (1,056).
- En natif, la simulation longue gagne un facteur de 1,087 et le produit modifié de 1,041. Le facteur du petit script avec affichage reste proche de 1 (1,005). La FFT répétée recule à 0,961. Les p95 de la galerie portable et du chemin historique de courbe 3D native restent variables.
- Les médianes des pics RSS passent de 88 556 à 88 932 Kio en portable et de 70 508 à 70 448 Kio en natif.
- Contrôle complémentaire sous Windows, sur 1 001 appels portables alternés après 100 passages de chauffe. Sur le petit script avec affichage, la médiane passe de 0,0772 à 0,0791 ms et le p95 de 0,3494 à 0,3571 ms. Sur une identité trigonométrique à entrée variable, la médiane passe de 0,0573 à 0,0581 ms. Chaque appel vérifie la sortie et les deux sessions sont comparées périodiquement au format MAT. Le recul Linux reste à expliquer.

### Reproduire les mesures

Suivre le protocole de la 0.39.0 ci-dessous avec les numéros de campagnes et la référence de cette version. Ajouter au dossier de référence `format.json` produit par `node docs/bench-format.cjs` depuis la racine et `zoom.json` produit par `node test/zoom.cjs ANCIEN_OUT NOUVEAU_OUT zoom.json` depuis le répertoire extension. Les deux chemins désignent les dossiers extension/out extraits des VSIX. Utiliser le [générateur 0.40](report-040.py). Les [tests du formateur](formatage.md) utilisent exclusivement des copies pour les comparaisons numériques.

## Version 0.39.0 · 16 et 17 décembre 2026

[Rapport interactif hors ligne](performances-0.39.0.html) · [Données brutes](benchmark-0.39.0.json) · [Référence MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49878827440) · [Compilation produit](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49878827392) · [Validation multiplateforme](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49880148694)

### Résultats numériques et périmètre des mesures

Sur Linux x64, Rust seul puis les workers portable, natif et automatique reproduisent chacun 227 sorties de MATLAB, soit 88 146 valeurs dans les tolérances. Les VSIX portable et Windows x64 réextraits reproduisent les 227 sorties dans les trois modes. Les 215 sorties communes avec la 0.38.0 ont les mêmes dimensions et écarts maximaux dans chaque mode. Les 12 nouvelles sorties de `normalize` ajoutent 122 valeurs. Les 16 cas chronométrés contrôlent séparément 149 800 valeurs.

Sur l’AMD EPYC 9V74 de la référence, Rust seul devance MATLAB en médiane sur les sept scripts historiques. Le worker automatique en devance six. La SVD 40 × 40 prend 0,1562 ms en automatique contre 0,1240 ms pour MATLAB. D’autres cas du banc élargi, dont le produit vectoriel, restent défavorables. Les temps des workers incluent les communications et excluent l’interface. Ces mesures ne classent pas les environnements complets.

| Démarrage Linux, ms | Premier appel p50 / p95 | Appel chaud p50 / p95 |
|---|---:|---:|
| Portable | 35,86 / 45,96 | 0,0376 / 0,0712 |
| Natif | 25,86 / 29,76 | 0,1355 / 0,2404 |
| Automatique | 36,87 / 43,49 | 0,0381 / 0,0770 |

### Comparaison avec la 0.38.0

Les [campagnes 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49879917602), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49879941247), [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49879970506), [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49879995341) et [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49880022582) comparent les deux versions sur la même machine Linux x64 dans chaque paire. Les processeurs varient entre paires. Chaque facteur est la médiane des cinq rapports de temps ancien/nouveau, indépendamment des médianes de temps. Au-dessus de 1, la 0.39.0 est plus rapide.

| Cas | Portable p50 / p95 | Natif p50 / p95 |
|---|---:|---:|
| Petit script avec affichage, données variables | 1,181 / 1,091 | 0,971 / 1,079 |
| Cycle de 32 SVD de taille 64 × 64 | 3,856 / 1,262 | 2,608 / 1,161 |

Le petit script passe de 0,0834 à 0,0684 ms en portable et de 0,1039 à 0,1053 ms en natif. L’affectation scalaire variable avec relecture de contrôle gagne un facteur médian de 1,080 et 1,030 respectivement. La répétition consécutive d’une même affectation littérale atteint 17,52 et 39,55 grâce à la [réutilisation de la réponse](rust.md). Ce cas ne représente pas un nouveau calcul. Le [cache SVD](svd-039.md) gagne 24 Kio de capacité et évite les évictions sur le cycle de 32 matrices. Avec modification indexée, les facteurs restent proches de 1 (1,016 et 0,997). Sur la mesure de mémoire des campagnes, la médiane des pics RSS passe de 88 816 à 87 940 Kio en portable et de 70 380 à 70 508 Kio en natif.

| TR-BDF2 WebAssembly direct | p50 avant → après, ms | Facteur p50 | Facteur p95 |
|---|---:|---:|---:|
| Boucle, 1 001 instants | 0,9535 → 0,2316 | 4,21 | 3,85 |
| Asservissement, 2 001 instants | 2,0773 → 0,4060 | 5,09 | 5,37 |
| Deux constantes de temps, 2 001 instants | 2,0775 → 0,3979 | 5,11 | 4,67 |

Les trois cas ont une référence analytique et aucun écart observé entre versions sur 51 mesures par cas et campagne. La [factorisation réutilisée](solveur-raide.md) vise les graphes linéaires admissibles. RK4 reste proche de 1 (0,990 à 1,004). La trace longue portable recule à 0,966 et la galerie native à 0,949. Le p95 du chemin historique MFP1 de la courbe 3D portable passe de 0,709 à 2,931 ms et varie fortement entre campagnes. Avec les colonnes séparées du chemin de production, la préparation des quatre scènes gagne de 1,04 à 1,074 en médiane.

### Rotation dans VS Code

Deux profils isolés Windows x64, VS Code 1.150.0, accélération GPU désactivée. Le panneau de mesure utilise un canevas de 391 × 267 pixels CSS, cinq rotations de chauffe et 31 rotations clavier jusqu’au prochain rappel d’animation. Cette durée inclut l’attente du rappel. Elle ne mesure pas la présentation physique de l’image.

| Scène et profil | p50 avant → après, ms | p95 avant → après, ms |
|---|---:|---:|
| Hélice portable | 16,8 → 16,5 | 17,85 → 17,90 |
| Hélice natif | 16,3 → 17,2 | 17,55 → 18,55 |
| Surface portable | 21,9 → 19,1 | 24,60 → 21,50 |
| Surface natif | 22,9 → 20,1 | 26,95 → 21,65 |

Le gain sur la surface ne s’étend pas à l’hélice native. Le rapport sépare ces mesures des essais Chromium sans fenêtre et du transfert seul. Dans le profil portable, l’aller-retour de 8 192 points 3D passe de 11,16 ms avec des tableaux à 3,54 ms en binaire, à version identique.

### Reproduction

Extraire l’artefact de référence et les cinq artefacts de comparaison dans des répertoires distincts. Dans le premier, placer `reference.txt` contenant le numéro du run MATLAB, `render-old.json` et `render-new.json` produits par les deux passages Chromium. Pour `webview.json`, utiliser deux clés `portable` et `native`. Pour chacune, compléter l’objet MFV_WEBVIEW avec les propriétés `figures` (MFV_FIGURES) et `rotation` (MFV_ROTATION) des journaux VS Code. Lancer [le générateur](report-039.py) depuis la racine.

~~~sh
python docs/report-039.py ref 49879917602=paire1 49879941247=paire2 49879970506=paire3 49879995341=paire4 49880022582=paire5
~~~

## Version 0.38.0 du 16 décembre 2026

[Rapport interactif hors ligne](performances-0.38.0.html) · [Données et échantillons](benchmark-0.38.0.json) · [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49871723367) · [Six VSIX de 99f0b99](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49871723523)

Cinq comparaisons Linux x64 ([1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49873097285) · [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49873116290) · [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49873139169) · [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49873158632) · [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49873183773)) opposent chaque fois la [0.37.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49853697329) à la 0.38.0 sur le même processeur. Les machines diffèrent entre campagnes. Les temps en ms sont les médianes des cinq statistiques correspondantes. Les facteurs sont les médianes des cinq rapports de temps 0.37 / 0.38 calculés par paire. Ils peuvent donc différer du quotient des deux colonnes de temps. Au-dessus de 1, la 0.38 est plus rapide.

### Du calcul à la figure portable

La [sonde 3D](bench-figures-038.cjs) alterne les deux workers WebAssembly, chacun avec son propre adaptateur TypeScript. Après dix passages de chauffe, elle mesure 101 appels par scène et par version. Le chronomètre inclut le calcul et le décodage par l’hôte. Après chaque appel, la sonde compare les descriptions, les octets de toutes les coordonnées, le texte et les variables. Les quatre scènes progressent sur les cinq machines au p50 et au p95.

| Scène | Médiane 0.37 → 0.38 | p95 0.37 → 0.38 | Facteur p50 | Facteur p95 |
|---|---:|---:|---:|---:|
| Hélice de 8 192 points | 0,873 → 0,331 | 1,077 → 0,496 | 2,556 | 2,251 |
| Hélice déphasée à chaque appel | 0,850 → 0,388 | 0,974 → 0,459 | 2,142 | 2,182 |
| Nuage de 16 000 points | 1,175 → 0,307 | 1,512 → 0,514 | 3,956 | 3,144 |
| Surface de 81 × 81 | 0,744 → 0,399 | 1,017 → 0,611 | 1,903 | 1,695 |

Sous Windows x64, la trajectoire dense passe de 2,579 à 1,443 ms en médiane et l’hélice variable de 3,754 à 3,619 ms. Dans VS Code 1.150.0, l’aller-retour de 192 Kio vers une webview de l’édition portable 0.38 prend 12,53 ms en tableaux contre 4,13 ms en binaire (p95 de 24,74 et 19,73 ms). Il s’agit d’une comparaison de formats au sein de la même version. La page lit les valeurs et renvoie une somme de contrôle.

Le [dessin](../extension/test/render.cjs) reste le poste le plus long sur ces exemples. Dans Chromium 160 à 1 300 × 820, le traitement synchrone de l’hélice reste à 9,4 ms. Du message reçu au deuxième rappel d’affichage, la médiane passe de 81,5 à 72,9 ms pour l’hélice, de 37,9 à 53,5 ms pour les deux vues et de 83,7 à 89,0 ms pour une surface de 41 × 41. Le code de dessin est inchangé. La charge du poste et la synchronisation du navigateur influencent ces délais. Les trois sondes couvrent des étapes et des environnements différents. Leurs temps ne s’additionnent pas.

### Cache SVD et solveurs couplés

Le [banc SVD](bench-svd-cache.cjs) alterne les appels dans deux sessions persistantes. Il vérifie les empreintes des sauvegardes MAT en dehors des 200 mesures par cas. Les matrices sont réelles, de taille 64 × 64. La [limite de mémoire](svd-038.md) permet d’en conserver 31 à cette taille. Une seule entrée modifiée suffit à imposer une nouvelle décomposition.

| Spectres | Facteur portable p50 | Portable p95 | Natif p50 | Natif p95 |
|---|---:|---:|---:|---:|
| Une matrice répétée | 0,972 | 0,664 | 1,004 | 1,043 |
| Deux en alternance | 0,971 | 0,906 | 1,022 | 0,918 |
| Quatre | 1,015 | 1,004 | 1,001 | 0,963 |
| Cinq | 5,947 | 4,808 | 3,157 | 2,410 |
| Huit | 5,760 | 4,430 | 3,112 | 2,434 |
| Seize | 4,793 | 2,490 | 2,933 | 2,002 |
| Trente-deux | 0,999 | 1,039 | 1,002 | 0,988 |
| Modification de A(63,64) | 0,977 | 0,985 | 0,999 | 0,985 |

Le [banc RK4](bench-rk4.cjs) appelle directement les modules WebAssembly extraits. Il inclut la compilation du système et la création de la trame binaire. Les 51 appels mesurés après 11 échauffements par version donnent des trames identiques octet par octet. L’écart absolu maximal à la solution analytique sur les six cas reste inférieur à 1,38 × 10⁻⁹.

| Modèle | Médiane 0.37 → 0.38 | p95 0.37 → 0.38 | Facteur p50 | Facteur p95 |
|---|---:|---:|---:|---:|
| Moteur, fixe, 20 001 points | 2,237 → 2,097 | 3,916 → 3,544 | 1,065 | 1,105 |
| Moteur, fixe, 201 points | 0,048 → 0,047 | 0,070 → 0,065 | 1,013 | 1,102 |
| Moteur, adaptatif, 2 001 points | 0,660 → 0,617 | 0,691 → 0,643 | 1,069 | 1,028 |
| Rétroaction, fixe, 2 001 points | 0,619 → 0,281 | 0,788 → 0,394 | 1,982 | 2,045 |
| Position et vitesse, fixe, 20 001 points | 5,833 → 2,448 | 5,912 → 2,503 | 2,145 | 2,083 |
| Position et vitesse, adaptatif, 2 001 points | 1,639 → 0,753 | 1,824 → 1,082 | 1,942 | 1,954 |

La répétition sur Windows donne des facteurs de 2,19 et 1,64 sur la [boucle de position](asservissement.md). Sur le moteur à pas fixe, elle donne 0,72 et 0,89 pour les grilles longue et courte. Le profil [électrothermique](joule-mixte.md) utilise TR-BDF2 et fait l’objet d’un contrôle distinct. Sur les VSIX Windows et portable, [SciPy DOP853](../test/coupled-heat.py) fournit les neuf courbes de référence à 1 201 instants. L’écart maximal de température reste inférieur à 0,000162 °C et le résidu du bilan d’énergie à 0,050 J.

### Régressions et démarrage

Le [banc général](bench-037.cjs) conserve les 27 cas par moteur, avec 31 mesures par version. Le p95 du retour 3D portable historique baisse de 3,365 à 2,537 ms. Le premier appel portable passe de 22,59 à 22,66 ms et le natif de 30,66 à 30,60 ms. Les pics RSS médians sur 80 produits passent de 88 584 à 88 044 Kio en portable et de 70 424 à 70 488 Kio en natif. Ce test mémoire ne remplit pas le cache SVD.

Les petits calculs restent sensibles à la charge. L’affectation scalaire native est plus lente sur les cinq machines (facteur médian de 0,930). En portable, le p95 des deux calculs suivis d’un affichage monte de 0,198 à 0,608 ms. La [FFT répétée sans worker](fft-036.cjs) affiche un facteur de 0,963 sur les médianes, contre 1,000 sur deux fréquences variables. La SVD portable avec modification indexée ralentit dans les cinq campagnes, alors que le scénario à matrice variable du banc général donne 1,016. Ces bancs incluent des coûts différents.

Sur Windows, quatre répétitions du banc SVD portable alternant l’ordre de chargement des deux versions donnent un facteur médian de 3,11 sur cinq matrices, 1,00 sur trente-deux, 0,94 sur une seule et 1,02 avec modification indexée. Les deux contrôles avec une même version des deux côtés donnent des facteurs de 0,76 et 0,97 sur la matrice unique. Les faibles écarts de temps sur ces cas demandent donc une mesure du moteur isolé.

Un contrôle supplémentaire sous Windows x64 appelle directement les modules WebAssembly extraits, dans les deux ordres de chargement. Après dix lots de chauffe par ordre, il mesure 40 moyennes de 40 appels pour chaque SVD et vérifie les sauvegardes MAT à chaque lot. Sur le cycle de cinq matrices, le temps médian par appel passe de 441,66 à 4,67 µs. La 0.37 recalcule chaque spectre alors que la 0.38 retrouve chaque entrée après échauffement. Sur une seule matrice répétée, il passe de 3,84 à 4,02 µs. Sur une matrice modifiée à chaque appel, il passe de 486,18 à 483,30 µs. Le coût d’une décomposition sur des données nouvelles reste donc proche. Les fichiers `mesures/svd-direct.cjs` et `mesures/svd-direct.json` de l’archive de livraison contiennent la sonde et les résultats.

### Référence MATLAB et reproduction

Chaque configuration Linux valide 215 sorties représentant 88 024 valeurs. Le [scénario de normes](../test/parity/norm_lanes.m) ajoute 12 sorties et 178 valeurs. Les 16 chronométrages contrôlent séparément 149 800 valeurs. Sur cet AMD EPYC 9V45, Rust seul et les trois modes du worker devancent MATLAB en médiane sur les sept scripts historiques. L’écart sur la puissance matricielle en automatique est faible (0,108 contre 0,111 ms). Sur les autres scripts, le système modifié et le produit vectoriel restent plus rapides sous MATLAB que dans le worker automatique. La simulation reçoit un modèle déjà analysé côté worker, tandis que MATLAB prépare le modèle Simulink. Le score historique exclut ces scénarios. Le worker automatique met 32,63 ms au démarrage et 0,031 ms à chaud pour l’affectation scalaire. Le test exclut l’ouverture de VS Code et son interface.

Sur Windows x64, les VSIX installés dans des profils isolés de VS Code 1.150.0 ont passé les tests d’intégration de l’hôte et neuf fonctions de [Modern Robotics](https://github.com/NxRLab/ModernRobotics). Les workers des archives ont également exécuté cinq fonctions de [Spatial Math](https://github.com/petercorke/spatialmath-matlab) sur les [entrées indiquées](../test/coupled-project.cjs). Ces essais ne couvrent pas les bibliothèques complètes. Les modes portable, natif et automatique reproduisent les 203 sorties de la 0.37 sur 87 846 valeurs avec les mêmes dimensions et écarts absolus maximaux, puis valident les douze sorties supplémentaires en 0.38.

La [vérification après retrait du test dupliqué](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49873343921) compte 209 tests Rust et 51 tests d’intégration sur Linux x64 avec le moteur natif. Le portable en réussit 48 et en ignore trois réservés au natif. Cette correction ne modifie aucun fichier du produit.

Pour reconstruire le rapport, extraire l’artefact MATLAB dans `REFS` et placer son numéro d’exécution dans `reference.txt`. Depuis `extension`, exécuter `node test/render.cjs CHEMIN_EXTENSION_OUT DESTINATION` pour chaque version et copier les résultats sous `REFS/render-old.json` et `REFS/render-new.json`. Construire `REFS/webview.json` avec les objets `MFV_WEBVIEW` des profils `portable` et `native`, chacun enrichi d’une propriété `figures` issue de `MFV_FIGURES`. Ces données sont aussi dans les sections `render` et `webview` du JSON publié. Extraire les cinq artefacts de [comparaison](../.github/workflows/compare-vsix.yml) et exécuter depuis la racine `python docs/report-038.py REFS ID1=DIR1 ID2=DIR2 ID3=DIR3 ID4=DIR4 ID5=DIR5`.

## Version 0.37.0 du 16 décembre 2026

[Rapport interactif](performances-0.37.0.html) · [Données et échantillons](benchmark-0.37.0.json) · [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49853697382) · [Build 396a132](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49853697329)

### Dessin dans le panneau

Sur Windows x64, la [sonde Playwright](../extension/test/render.cjs) présente 36 fois la même géométrie à chaque visionneuse dans Chromium 160, à 1 300 × 820 pixels. Les cinq premiers passages sont exclus. Le chronomètre part du message déjà disponible dans la page et s’arrête au deuxième rappel de trame. Ce délai inclut la synchronisation du navigateur. Il ne mesure ni la fréquence d’animation ni le parcours complet dans VS Code.

| Cas | Médiane 0.36 → 0.37 en ms | 95ᵉ percentile en ms |
|---|---:|---:|
| Hélice de 130 tours, 8 192 points | 250,5 → 72,1 | 272,25 → 93,95 |
| Surface de 41 × 41 points | 115,2 → 73,0 | 138,1 → 102,2 |
| [Vue mixte](../examples/trajectoire.m) | 37,5 → 34,3 | 52,8 → 50,4 |
| Courbe 2D, 8 192 points | 33,4 → 33,3 | 34,35 → 34,0 |

La durée synchrone de l’hélice passe de 9,1 à 8,1 ms. L’essentiel du gain observé intervient après le retour du gestionnaire. Les tracés pleins denses sont découpés sans retirer de points. Le banc utilise la visionneuse du premier candidat, dont les fichiers JavaScript ont les mêmes empreintes que ceux du VSIX final. Les essais de transport du rapport proviennent des deux profils VS Code 1.150.0 finaux. Ils comparent tableaux et binaire à l’intérieur de la 0.37 et excluent le dessin. D’autres tests tournaient sur le poste, ce qui limite l’interprétation des valeurs hautes.

### Calculs et solveurs

Cinq campagnes Linux x64 ([1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49855037426) · [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49855058702) · [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49855080813) · [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49855106049) · [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49855128201)) opposent chaque fois les VSIX [0.36.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49837394700) et 0.37.0 sur la même machine, en alternant l’ordre. Le tableau donne la médiane des cinq rapports de temps 0.36 / 0.37. Au-dessus de 1, la 0.37 est plus rapide. Les processeurs varient entre campagnes. Les rapports ne se déduisent donc pas de la division de deux médianes globales.

| Scénario | Portable p50 | Portable p95 | Natif p50 | Natif p95 |
|---|---:|---:|---:|---:|
| Affectation scalaire | 1,193 | 1,079 | 1,024 | 1,178 |
| Deux calculs et affichage | 1,154 | 1,447 | 1,172 | 1,144 |
| Affectation avec 66 variables | 1,590 | 1,023 | 1,270 | 1,328 |
| SVD sur deux matrices alternées | 5,269 | 4,364 | 2,765 | 2,198 |
| SVD sur quatre matrices alternées | 5,265 | 4,638 | 2,624 | 2,318 |
| SVD sur cinq matrices alternées | 0,991 | 1,002 | 0,994 | 0,976 |
| SVD avec modification de A(63,64) | 1,000 | 1,000 | 1,008 | 1,009 |
| Simulation avec 20 001 points | 2,150 | 2,117 | 1,967 | 1,818 |
| Retour de la trajectoire 3D à l’hôte | 0,984 | 0,312 | 1,019 | 1,261 |
| Démarrage du worker | 0,989 | 0,987 | 1,001 | 0,997 |

Le [banc général](bench-037.cjs) vérifie 27 cas par moteur, avec 31 mesures par version. Le retour des figures à l’hôte précède le dessin. Pour la 3D portable, la médiane des cinq p95 monte de 1,23 à 3,94 ms. La courbe 2D portable ralentit dans les cinq campagnes au p50 (facteur 0,971). Sur la SVD à entrées variables du banc général, facteurs de 0,986 en portable et 1,022 en natif. La FFT portable appelée directement varie peu, avec des facteurs médians de 0,993 à 0,999 sur les cinq cas FFT. Le pic RSS médian sur 80 produits passe de 87 920 à 88 292 Kio en portable et de 70 492 à 70 268 Kio en natif.

Les [premières mesures du cache](svd-037.md) sur aa8bacc ([1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49852902840) · [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49852921701) · [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49852940676) · [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49852964856) · [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49852982206)) ont révélé un surcoût systématique quand seul l’avant-dernier coefficient varie. Sur ce cas, facteurs de 0,967 en portable et 0,977 en natif, sans aucun gain sur les cinq campagnes. La [correction](https://github.com/MariusYvard/matlab-free-vscode/commit/396a1327b11e2f5558f7c76bdb8583885ca66943) vérifie d’abord le dernier indice différent. Les deux séries utilisent la même référence 0.36 et des machines distinctes. Le [banc dédié](bench-svd-cache.cjs) compare les empreintes des sauvegardes MAT hors chronométrage et recueille 200 mesures par cas. Au-delà des quatre entrées, les évictions annulent le bénéfice.

En [WebAssembly direct](bench-rk4.cjs), chaque simulation comprend la compilation du système et la création de la trame binaire. Les 51 chronométrages par version sont précédés de 11 échauffements. Les trames sont identiques octet par octet. Sur le moteur, le facteur médian atteint 2,068 à pas fixe pour 20 001 points, 1,536 pour 201 points et 2,105 en adaptatif pour 2 001 points. L’écart absolu maximal à la solution analytique reste inférieur à 1,38 × 10⁻⁹. Sur la boucle avec rétroaction à pas fixe, le facteur tombe à 1,048 et le p95 à 0,988. Cette dernière mesure vérifie uniquement la stabilité par rapport à la version précédente.

### Référence MATLAB et reproduction

Les quatre configurations respectent les tolérances sur 203 sorties, soit 87 846 valeurs par configuration. Le [nouveau scénario](../test/parity/spectral_cycle.m) apporte 10 sorties et 84 valeurs. Les 16 chronométrages contrôlent séparément 149 800 valeurs. Sur les sept scripts historiques du Xeon 6975P-C, Rust seul devance MATLAB en médiane sur sept, le worker natif sur six et les workers automatique et portable sur cinq. En automatique, la puissance matricielle et la FFT répétée restent derrière MATLAB. Le démarrage médian du worker automatique prend 30,78 ms, contre 0,042 ms à chaud pour l’appel court. Le banc exclut l’interface de VS Code. La simulation hors score fournit un système déjà analysé aux workers et inclut la préparation du modèle côté Simulink.

Pour reproduire le rapport, extraire l’artefact MATLAB dans `REFS`, y placer le numéro du run MATLAB dans `reference.txt` et les deux résultats de `node test/render.cjs CHEMIN_EXTENSION_OUT DESTINATION` depuis `extension` dans `render-old.json` et `render-new.json`. Construire `webview.json` avec les objets `MFV_WEBVIEW` des profils `portable` et `native`, chacun enrichi d’une propriété `figures` issue de `MFV_FIGURES`. Extraire chaque artefact de [comparaison](../.github/workflows/compare-vsix.yml) dans son propre répertoire et exécuter `python docs/report-037.py REFS ID1=DIR1 ID2=DIR2 ID3=DIR3 ID4=DIR4 ID5=DIR5`. Le JSON publié contient également les échantillons des deux visionneuses et des deux profils sous `render` et `webview`.

## Version 0.36.0 du 16 décembre 2026

[Rapport interactif](performances-0.36.0.html) · [Données brutes](benchmark-0.36.0.json) · [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49836307846) · [Build du code mesuré](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49836307887)

### Retour des figures et latence dans VS Code

Sur cinq campagnes Linux x64, le temps médian de calcul et de retour des figures à l’hôte diminue dans chaque campagne. Le [banc](bench-036.cjs) compare les tableaux historiques au décodage de la [trame MFP1](rust.md). Il vérifie l’égalité du rapport complet après chaque mesure. La génération du HTML, le trajet jusqu’à la webview et le dessin ne font pas partie de cette comparaison.

| Scénario | Facteur portable | Facteur natif |
|---|---:|---:|
| Courbe de 8 192 points | 3,449 | 2,713 |
| Trajectoire 3D de 8 192 points | 3,752 | 2,960 |
| [Galerie mixte](../examples/figures.m) | 2,878 | 2,626 |
| Création du worker et premier affichage texte | 1,005 | 1,008 |

Les facteurs sont les médianes de cinq rapports de temps 0.35.0 / 0.36.0. Une valeur supérieure à 1 indique une accélération. Le premier appel crée un worker neuf, demande le diagnostic préalable en 0.35 seulement, vérifie le résultat de `disp(6*7)` et exclut la fermeture. Le bénéfice de supprimer cet échange reste inférieur à 1 % en médiane.

Sur Windows x64, la [sonde VS Code 1.150.0](../extension/test/webview-roundtrip.cjs) mesure séparément les deux représentations dans la **même version 0.36**. Elle chronomètre l’aller-retour, la lecture de toutes les valeurs et la somme de contrôle. Les durées ci-dessous sont en millisecondes après cinq échauffements et 31 mesures alternées. Elles excluent la construction du message et le rendu. On ne peut pas les additionner aux résultats Linux.

| Profil et données | Tableaux p50 | Binaire p50 | Tableaux p95 | Binaire p95 |
|---|---:|---:|---:|---:|
| Portable, courbe | 7,668 | 3,205 | 17,907 | 8,249 |
| Portable, 3D | 10,884 | 3,304 | 12,704 | 5,454 |
| Natif, courbe | 7,856 | 2,994 | 13,851 | 6,052 |
| Natif, 3D | 10,947 | 3,414 | 13,375 | 4,309 |

### FFT, SVD et autres régressions

Les campagnes [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49837845327), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49837865995), [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49837892149), [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49837912793) et [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49837934364) utilisent les VSIX extraits sur des processeurs Intel Xeon 6975P-C, 6973P-C et AMD EPYC 9V74. Chaque paire partage la même machine. Le rapport donne les 25 scénarios par moteur, les échantillons, le p95 et les empreintes des fichiers. Les deux versions utilisent le format binaire des simulations.

| Scénario | Facteur portable | Facteur natif |
|---|---:|---:|
| FFT complexe de 997 points variables | 1,081 | 1,010 |
| FFT de 8 192 points, deux fréquences modifiées | 0,991 | 0,976 |
| FFT de 8 192 points répétée | 0,991 | 0,992 |
| SVD sur une nouvelle matrice réelle | 1,083 | 1,147 |
| SVD et rang sur une matrice renouvelée | 1,054 | 1,078 |
| SVD répétée | 1,029 | 0,944 |
| Affectation scalaire | 0,905 | 0,980 |
| Simulation de 20 001 points | 0,921 | 1,002 |
| Résolution répétée d’un système | 1,024 | 0,867 |

Les deux régressions ciblées de la 0.35 changent de sens dans les cinq campagnes, pour la FFT portable de longueur 997 et la SVD native sur matrice renouvelée. Le facteur médian au p95 vaut respectivement 1,137 et 1,219. Les [appels directs WebAssembly](fft-036.cjs) donnent 1,243 sur le script de longueur 997 et 1,004 sur celui à deux fréquences. Ce test inclut la préparation des données. Il ne prouve aucune accélération générale du noyau FFT. Chaque série comporte 40 moyennes de 32 appels, avec deux ordres de chargement et contrôle du fichier MAT après chaque lot.

La SVD répétée en natif ralentit d’environ 6 % en médiane. Le temps de la longue simulation portable augmente d’environ 9 % et celui de l’affectation portable de 10 %, dans les deux cas avec cinq ralentissements sur cinq. Le [contrôle Windows complémentaire](latency-036.cjs), sur un poste chargé, donne des facteurs de 0,988 et 1,007 pour la simulation WebAssembly sans worker selon l’ordre de chargement. Pour la SVD native répétée en boucles de 32, les facteurs sont 1,169 et 0,879. Ces résultats ne permettent pas d’attribuer les ralentissements Linux à une cause unique. Les écarts restent à traiter.

Le pic RSS du banc séparé de 80 produits en 0.36 va de 88 140 à 88 876 Kio en portable et de 70 320 à 70 652 Kio en natif. Il ne couvre pas toute la mémoire de VS Code ni le rendu des figures.

### Comparaison avec MATLAB

Sur Linux AMD EPYC 7763, les quatre configurations valident 193 sorties sur 87 762 valeurs. Le [contrôle des normes](../test/parity/spectral_norm.m) en ajoute 12 sur 102 valeurs. Le banc de performances contrôle séparément 149 800 valeurs finales sur 16 scénarios. Les durées médianes en millisecondes comprennent l’interprétation du script et, pour les trois dernières colonnes, les échanges avec le worker. Le lancement de VS Code et le dessin sont exclus.

| Scénario | MATLAB | Rust seul | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|
| FFT à deux fréquences modifiées | 0,879 | 0,156 | 0,561 | 0,400 | 0,407 |
| FFT complexe de 997 points | 0,599 | 0,036 | 0,280 | 0,233 | 0,221 |
| SVD sur une nouvelle matrice | 0,603 | 0,121 | 0,403 | 0,312 | 0,348 |
| SVD et rang sur une nouvelle matrice | 0,821 | 0,123 | 0,415 | 0,330 | 0,316 |

Rust seul obtient sept médianes inférieures à MATLAB sur les sept scripts historiques. Le mode automatique en obtient cinq. La puissance matricielle et la SVD répétée prennent respectivement 0,215 et 0,229 ms en Auto contre 0,179 et 0,177 ms dans MATLAB. Certains scripts bénéficient du cache. Les processeurs des références MATLAB changent entre versions. Pour comparer les versions, utiliser les campagnes appariées. Le scénario de simulation donne au worker un modèle déjà analysé tandis que MATLAB prépare Simulink et collecte les résultats.

Le premier calcul scalaire avec création du worker prend 45,279 ms en portable, 33,389 ms en natif et 46,361 ms en Auto sur onze essais. Les médianes à chaud sont respectivement 0,073, 0,186 et 0,081 ms.

### Reproduire les mesures

- Lancer [la parité](../.github/workflows/numerical.yml) et [le build](../.github/workflows/build-vsix.yml). La [comparaison](../.github/workflows/compare-vsix.yml) publiée ici emploie les builds 49825732764 et 49836307887. Les artefacts GitHub sont temporaires. Pour le diagnostic local, passer à `node docs/latency-036.cjs` les deux dossiers contenant les archives extraites sous `portable/` et `native/`.
- Extraire la référence et les cinq campagnes dans six dossiers distincts. Dans le dossier de référence, créer `webview.json` avec les clés `portable` et `native`. Pour chacune, utiliser le JSON de `MFV_WEBVIEW` et ajouter sous `figures` le JSON de `MFV_FIGURES` du [test hôte](../extension/test/vscode.cjs) avec `MFV_COMPANION=1` et `MFV_EXPECT` réglé sur `wasm` ou `native`.
- Exécuter `python docs/report-036.py DOSSIER_REFERENCE ID1=DOSSIER1 ID2=DOSSIER2 ID3=DOSSIER3 ID4=DOSSIER4 ID5=DOSSIER5`. Les vérifications du générateur s’appliquent aux nombres de cas et d’échantillons ainsi qu’aux contrôles numériques des artefacts.

## Version 0.35.0 du 16 décembre 2026

[Rapport interactif](performances-0.35.0.html) · [Données brutes](benchmark-0.35.0.json) · [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49825732615) · [Build du code mesuré](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49825732764)

### Parité numérique et mesures avec MATLAB

Les quatre modes Linux x64, CLI, portable, natif et automatique, valident 181 sorties sur 87 660 valeurs. La [nouvelle série SVD](../test/parity/svd_forms.m) ajoute 15 sorties et 149 valeurs. Le banc de performances contrôle séparément 149 800 valeurs finales sur 16 scénarios. Il exige des tableaux finis de mêmes dimensions et applique la tolérance `2e-9 + 2e-7 × abs(référence)`. Les comparaisons entre versions sont distinctes de cette exécution de référence.

Sur un AMD EPYC 9V74, cinq passages de chauffe et 31 mesures donnent les médianes suivantes en millisecondes. Les colonnes Portable, Natif et Auto incluent le worker du VSIX et les échanges. Le lancement de VS Code et le dessin sont exclus. Les scripts comprennent la création des données, l’interprétation et la gestion des variables.

| Scénario | MATLAB | Rust seul | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|
| FFT à deux fréquences modifiées | 0,913 | 0,160 | 0,570 | 0,366 | 0,388 |
| FFT complexe de 997 points | 0,605 | 0,042 | 0,303 | 0,188 | 0,184 |
| SVD sur une nouvelle matrice | 0,615 | 0,155 | 0,531 | 0,363 | 0,326 |
| SVD puis rang sur la même matrice renouvelée | 0,818 | 0,155 | 0,433 | 0,334 | 0,336 |

Sur les sept scripts historiques, Rust seul obtient sept médianes inférieures à MATLAB et Auto en obtient six. La puissance matricielle prend 0,253 ms en Auto contre 0,186 ms dans MATLAB. La SVD répétée est proche en médiane (0,156 contre 0,160 ms) mais son p95 en Auto monte à 0,379 ms contre 0,194 ms dans MATLAB. Le produit vectoriel, hors série historique, reste plus lent en Auto. Les scripts réutilisant des matrices identiques peuvent bénéficier du cache.

Le lancement du worker avec première affectation scalaire prend en médiane 46,890 ms en portable et 34,561 ms en natif sur onze essais. En session chaude, la même opération prend respectivement 0,076 et 0,161 ms. Le rapport donne aussi les mesures automatiques.

### Trajet des traces dans VS Code

Sur Windows x64, Intel Core Ultra 7 258V et VS Code 1.150.0, la sonde envoie une simulation déjà calculée de 20 001 points, soit 320 144 octets en binaire. Les deux messages sont préparés avant la mesure. L’ordre alterne, avec cinq échauffements et 31 mesures par format. La webview lit le temps et la trace, puis renvoie une somme dont l’hôte vérifie l’égalité. Les temps incluent l’aller-retour et excluent le solveur et le dessin.

| Profil installé | Tableaux, p50 / p95 en ms | Binaire, p50 / p95 en ms |
|---|---:|---:|
| Portable | 22,97 / 147,12 | 4,95 / 33,79 |
| Windows x64 | 32,35 / 59,10 | 5,17 / 10,33 |

Le poste exécutait aussi des tests et compilations. Les latences hautes, surtout dans le profil portable, rendent les durées absolues sensibles à la charge. Comparer les formats au sein d’une ligne, sans en déduire une différence de vitesse des moteurs. Les profils de la première compilation ont donné 16,20 → 3,91 ms et 21,47 → 4,46 ms en médiane. Le transport des figures générales et la mémoire partagée restent à étudier.

### Comparaison avec la 0.34

Pour chaque version, le banc extrait les workers des VSIX. Il fait alterner l’ordre de passage, écarte cinq échauffements et conserve 31 durées par scénario, sans retirer les mesures extrêmes. Le [script de comparaison](bench-035.cjs) vérifie les réponses et le contenu MAT à chaque entrée variable, ainsi que l’égalité des colonnes et un point de la solution analytique du moteur. Les deux versions utilisent le même adaptateur TypeScript. Les rapports ci-dessous sont les médianes de cinq rapports de médianes, chaque paire étant exécutée sur la même machine Linux x64. Au-dessus de 1, la 0.35 prend moins de temps.

| Calcul | Portable | Natif |
|---|---:|---:|
| FFT répétée de 8 192 points | 1,057 | 1,040 |
| FFT, une fréquence modifiée | 1,089 | 1,042 |
| FFT, deux fréquences modifiées | 1,122 | 1,031 |
| FFT complexe de 997 points | 0,963 | 1,092 |
| Valeurs singulières répétées | 1,064 | 1,015 |
| SVD sur une nouvelle matrice | 1,047 | 0,966 |
| SVD puis rang, matrice renouvelée | 1,368 | 1,381 |
| Simulation et préparation de 201 points | 1,281 | 1,213 |
| Simulation et préparation de 20 001 points | 1,695 | 1,932 |
| Import de 60 003 valeurs | 6,096 | 5,700 |
| Somme de carrés de 4 096 valeurs | 1,289 | 1,187 |

La simulation longue inclut le solveur et la préparation par l’hôte. Le banc reproduit la conversion en tableaux et estime la sérialisation des messages de la 0.34 avec `JSON.stringify`. Le nouveau chemin envoie la trame brute. Le décodage de contrôle se fait après la mesure. L’import compare deux messages préparés en amont et vérifie les 60 003 valeurs dans la session. Ces durées sont distinctes du trajet dans VS Code.

La [mesure directe du module portable](fft-034.cjs) couvre deux ordres de chargement, 40 lots de 32 appels et un contrôle MAT par lot. Sur le signal à deux fréquences variables, la médiane des rapports vaut 1,162. La préparation du signal seul atteint 1,168. La FFT après modification d’un seul élément reste proche de 1, à 1,009. Le gain concerne surtout la préparation des entrées.

Des ralentissements subsistent. La SVD native sans réutilisation perd environ 3,5 % en temps médian, et la FFT de longueur première en portable environ 3,8 %. Le temps de la réponse à un échelon augmente en portable dans les cinq campagnes, de 2,6 % en médiane. Le rapport donne les 21 cas, le p95 et les résultats de chaque machine.

Sur le test séparé de 80 produits, le pic RSS mesuré par `/usr/bin/time` en 0.35 va de 86 788 à 87 408 Kio pour le portable et de 69 252 à 69 584 Kio pour le natif. La mesure ne représente pas la somme des mémoires de tous les processus de VS Code. Aucun gain mémoire général n’est établi.

### Contrôle de la régression sur les produits

Le premier [candidat](https://github.com/MariusYvard/matlab-free-vscode/commit/ada5e4c4cba6b8bf91783959ca28137999f50378) a ralenti la somme de carrés native dans quatre essais sur cinq. Le rapport médian était de 0,901 sur les campagnes [1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49823702023), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49823743602), [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49823765741), [4](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49824819104), [5](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49824838303). Le [correctif](https://github.com/MariusYvard/matlab-free-vscode/commit/b330fecc9881eba74fb33aed5652c72ec1743978) sélectionne la multiplication de matrices de même taille une fois avant la boucle de `.*`. Les valeurs complexes gardent la même formule.

Après correction, la somme de carrés est plus rapide que dans la 0.34 dans chacune des cinq campagnes, en natif et en portable. Le [contrôle complémentaire](reduction-035.cjs) compare deux répertoires contenant chacun les VSIX extraits dans `native/` et `portable/`. Le script vérifie la somme exacte 22 914 881 536 et distingue un appel isolé d’une boucle de 64 calculs dans une seule requête.

### Reproduction

- Lancer [la parité](../.github/workflows/numerical.yml) et [le build](../.github/workflows/build-vsix.yml) sur le code mesuré. Lancer [la comparaison](../.github/workflows/compare-vsix.yml) pour les builds 49807893311 et 49825732764. Les [scénarios](../test/perf) incluent des entrées répétées et modifiées. La simulation MATLAB prépare le modèle Simulink et collecte les sorties, tandis que le worker reçoit le diagramme déjà analysé.
- Extraire l’artefact de référence dans un dossier et les artefacts comparatifs dans des dossiers séparés. Relever les messages `MFV_WEBVIEW` de la [sonde](../extension/test/webview-roundtrip.cjs) en lançant [le test hôte](../extension/test/vscode.cjs) avec `MFV_COMPANION=1`, l’extension de test installée et `MFV_EXPECT` réglé sur `wasm` ou `native`. Dans le dossier des références, enregistrer les deux objets JSON sous les clés `portable` et `native` dans `webview.json`.
- Exécuter `python docs/report-035.py DOSSIER_REFERENCE ID1=DOSSIER1 ID2=DOSSIER2 …`. Le rapport autonome contient les séries brutes, les écarts numériques et les identifiants des campagnes. Les artefacts GitHub sont temporaires. Les résultats d’une nouvelle exécution dépendent du processeur, du système et de la charge.

## Version 0.34.0 du 16 décembre 2026

[Rapport interactif](performances-0.34.0.html) · [Données brutes](benchmark-0.34.0.json) · [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49807893262) · [Build du code mesuré](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49807893311)

Les quatre exécutions de parité Linux x64, CLI, portable, native et automatique, valident 166 sorties sur 87 511 valeurs. Les 19 nouvelles sorties couvrent 979 valeurs de fenêtres, spectres, densités et axes. Le banc distinct de douze scénarios contrôle 140 530 valeurs finales. Les tolérances sont `2e-9 + 2e-7 × abs(référence)` sur des tableaux finis de mêmes dimensions.

### Comparaison avec MATLAB

Médianes en millisecondes après cinq échauffements et 31 passages sur un AMD EPYC 9V74. Les scripts comprennent la création des données, l’interprétation et la gestion des variables. Le worker inclut les communications, sans lancement de l’éditeur ni rendu.

| Calcul | MATLAB | Rust seul | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|
| Produit 128² | 0,512 | 0,092 | 0,290 | 0,211 | 0,207 |
| Produit 256² | 2,353 | 0,346 | 0,727 | 0,501 | 0,472 |
| Puissance | 0,143 | 0,020 | 0,121 | 0,138 | 0,170 |
| FFT répétée | 0,241 | 0,079 | 0,243 | 0,217 | 0,227 |
| Filtrage | 0,526 | 0,170 | 0,330 | 0,304 | 0,340 |
| SVD | 0,1240 | 0,0103 | 0,1106 | 0,1338 | 0,1245 |
| Échelon | 1,351 | 0,189 | 0,425 | 0,321 | 0,320 |
| Simulation | 56,615 | 0,044 | 0,255 | 0,204 | 0,206 |
| Produit modifié | 0,917 | 0,222 | 0,540 | 0,361 | 0,367 |
| Balayage FFT | 0,656 | 0,125 | 0,472 | 0,341 | 0,346 |
| Système modifié | 0,453 | 0,224 | 0,648 | 0,365 | 0,365 |
| Produit vectoriel | 0,062 | 0,021 | 0,177 | 0,131 | 0,170 |

Les sept premières lignes donnent 7/7 pour Rust seul et 5/7 pour le worker automatique en médiane. La puissance et la SVD restent derrière MATLAB en automatique. Les scripts répétés réutilisent des résultats, y compris les fonctions trigonométriques. Simulink prépare le modèle et collecte les sorties alors que le worker reçoit le graphe déjà analysé. Aucun facteur général de supériorité ne peut être déduit de ces scores.

Le premier appel avec création du worker prend en mode automatique 36,51 ms en médiane et 41,51 ms au p95 sur onze essais. À chaud, les chiffres correspondants sont 0,066 et 0,102 ms. Voir le rapport pour les autres modes.

### Contrôles supplémentaires sur Windows x64

Sur les deux moteurs du VSIX Windows, [le contrôle FFT](fft-primes.py) fait varier les deux fréquences de signaux réels et complexes de 257, 509, 997, 4 093, 8 191, 8 192 et 16 384 points. NumPy vérifie séparément le signal, le spectre et la reconstruction. Pour chaque moteur, 56 scripts donnent 168 sorties sur 926 952 valeurs. Écart absolu maximal du spectre inférieur à 4,1 × 10⁻¹². Depuis la racine du dépôt, utiliser `python docs/fft-primes.py chemin/extension/out/worker.js` avec le VSIX Windows extrait.

Le [contrôle de mémoire](traces-memory.cjs) conserve 24 simulations de moteur de 20 001 points et mesure la variation du tas JavaScript après collecte. Les anciennes réponses occupent environ 22,0 à 23,1 Mo supplémentaires, les tableaux reconstruits depuis la trame binaire 9,7 Mo. Les vues typées retiennent exactement 7 683 456 octets de tampons et ajoutent environ 14 ko au tas. Les trames font 320 144 octets chacune. Les 591 037 octets de la représentation JSON réencodée servent de repère de taille, sans constituer une mesure des octets effectifs sur les tubes. Les essais dans les deux ordres excluent la mémoire du solveur, du processus natif et de l’affichage. Lancer `node --expose-gc docs/traces-memory.cjs ancien/extension/out nouveau/extension/out native` puis remplacer `native` par `wasm` pour les paquets portables. Ces observations locales ne donnent aucune garantie de pic mémoire en production.

### Comparaisons des paquets extraits

Les campagnes sur deux versions alternent l’ordre des appels sur le même runner Linux x64. Le [script](bench-034.cjs) contrôle les réponses et le MAT des calculs changeants à chaque passage. Pour les simulations, il compare toutes les colonnes et métadonnées à la réponse historique et la vitesse finale à la solution analytique. Le facteur est le quotient des médianes ancienne et nouvelle. Chaque intervalle ci-dessous donne les extrêmes de trois campagnes indépendantes, sans mélanger les échantillons de machines différentes.

| Scénario face à la 0.33 | Portable | Natif |
|---|---:|---:|
| Balayage FFT, une fréquence fixe | 1,08 à 1,22 | 1,05 à 1,11 |
| FFT, deux fréquences variables | 0,97 à 1,02 | 0,91 à 1,00 |
| Simulation, 201 points | 1,30 à 1,37 | 0,95 à 1,22 |
| Simulation, 20 001 points, tableaux JS | 1,68 à 1,77 | 1,71 à 1,83 |
| Simulation, 20 001 points, vues typées | 1,96 à 2,11 | 2,02 à 2,24 |

Dans la [première paire](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49808733939), le p95 natif de la grande trace passe de 8,978 à 5,420 ms à API constante. La ligne des vues compare le résultat historique à la restitution en Float64Array. Le modèle moteur et son solveur sont inclus dans chaque mesure. Le pic RSS sur une autre charge de 80 produits est compris entre 87 724 et 88 052 Kio en portable et entre 69 452 et 70 512 Kio en natif sur la 0.34. Cet indicateur de processus ne mesure pas la mémoire totale simultanée de VS Code, du moteur et de la webview.

Face à la 0.32, le balayage portable obtient 1,08 à 1,09 et un p95 inférieur dans les trois essais. Le [diagnostic sans worker](fft-034.cjs) utilise deux ordres d’instanciation, dix lots de chauffe par ordre et quarante moyennes par version, par lots de 32 appels. Il vérifie le MAT à la fin de chaque lot. Le gain direct sur le balayage est d’environ 1,18 face à la 0.32. La grille de sinus constante explique une part importante de la différence. Les transformations avec un échantillon modifié restent proches de la parité. Il n’y a pas d’accélération générale du noyau FFT. L’échelon portable perd 3 à 4 % face à la 0.33 et les séquences environ 2 %. Les petits écarts doivent être réévalués sur plusieurs processeurs.

### Reproduction

Le workflow [Compare verified VSIX pairs](../.github/workflows/compare-vsix.yml) prend les identifiants des builds 49785816689 ou 49777616711 et 49807893311. Il archive les empreintes des VSIX, données brutes, CPU et RSS. À partir de ces répertoires extraits et de l’artefact de référence, lancer `python docs/report-034.py chemin/reference 49808733939=chemin/paire1 ...`. Les six identifiants figurent dans le rapport. Le [banc de matrices](matrices-034.cjs) prend deux chemins `extension/out` extraits et le mode `wasm` ou `native`. Il compare une session contenant une seule matrice aux opérations MAT antérieures. L’entrée MAT est déjà encodée et sa lecture côté client après export n’est pas chronométrée. Le format MAT conserve son rôle d’échange de fichiers.

## Version 0.33.0 du 16 décembre 2026

[Rapport interactif hors ligne](performances-0.33.0.html) · [Mesures et écarts numériques](benchmark-0.33.0.json) · [Références MATLAB](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49782924896)

### Même serveur Linux x64, MATLAB R2025b Update 7 et workers des VSIX

Médianes en millisecondes sur Intel Xeon Platinum 8573C, cinq passages de chauffe puis 31 mesures par scénario et par moteur. Sérialisation et transport inclus pour le worker, affichage et activation de VS Code exclus. Le rapport donne aussi le 95ᵉ percentile, les échantillons, les résultats des contrôles et les durées à froid.

| Calcul | MATLAB | Rust seul | Portable | Natif | Auto |
|---|---:|---:|---:|---:|---:|
| Produit 128² | 0,454 | 0,320 | 0,519 | 0,562 | 0,524 |
| Produit 256² | 2,009 | 1,185 | 1,818 | 1,670 | 1,693 |
| Puissance 32 | 0,097 | 0,043 | 0,192 | 0,151 | 0,159 |
| FFT | 0,248 | 0,162 | 0,458 | 0,304 | 0,344 |
| Filtrage | 0,502 | 0,344 | 0,637 | 0,520 | 0,539 |
| SVD | 0,144 | 0,030 | 0,194 | 0,167 | 0,184 |
| Échelon | 1,896 | 0,209 | 0,428 | 0,318 | 0,423 |
| Simulation | 77,923 | 0,047 | 0,377 | 0,222 | 0,266 |
| Produit modifié | 1,034 | 0,401 | 0,942 | 0,753 | 0,753 |
| FFT modifiée | 0,860 | 0,186 | 0,578 | 0,367 | 0,435 |
| Second membre modifié | 0,593 | 0,500 | 0,800 | 0,683 | 0,657 |
| 1 024 produits vectoriels | 0,065 | 0,040 | 0,231 | 0,189 | 0,264 |

Sur les sept premiers scripts, Rust seul devance MATLAB dans sept cas et le mode automatique dans deux. Sur les quatre nouveaux scripts, les scores sont respectivement de quatre et deux. La simulation reste hors classement car Simulink prépare le modèle et le worker reçoit un système déjà analysé. La campagne de la 0.32 utilisait un autre processeur. Il faut comparer les versions sur une même machine pour estimer un gain.

La répétition profite au cache sur les deux produits, la puissance, la FFT et la SVD. Pour les trois essais modifiés, le texte du script incorpore à chaque tour une affectation différente. Le coût de réinterprétation peut varier entre MATLAB et Rust. Ces mesures renseignent sur la commande entière, pas sur le seul noyau numérique. La référence MATLAB contrôle le résultat final de chaque scénario avec la forme attendue, des valeurs finies et une tolérance de `2e-9 + 2e-7 × abs(référence)`. Les 112 834 valeurs antérieures sont conservées et 27 696 sont ajoutées. Les 147 sorties de parité sont vérifiées séparément sur 86 532 valeurs par la CLI et les trois modes du worker.

Le premier calcul scalaire automatique prend 47,381 ms en médiane sur 11 lancements, contre 0,061 ms à chaud. En natif forcé, 33,858 et 0,105 ms. En portable, 46,903 et 0,046 ms. Le mode auto choisit une voie appropriée pour de nombreux cas mais le choix reste heuristique, notamment sur le produit vectoriel.

### Comparaison directe 0.32.0 et 0.33.0

Les [première](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49784065856), [deuxième](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49784600994) et [troisième](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49784619232) campagnes alternent l’ordre des versions à chaque itération sur un même serveur. Les trois serveurs utilisent deux modèles de processeur. Les deux workers extraits sont appelés avec le même adaptateur TypeScript. Les sorties et résumés sont comparés à chaque passage. L’empreinte des fichiers MAT est comparée au dernier passage, et à chaque passage pour les trois scripts modifiés. Les comparaisons portent sur des moteurs fixes. Le facteur est la médiane 0.32 divisée par celle de la 0.33.

| Scénario | Natif, min à max | Portable, min à max |
|---|---:|---:|
| 16 commandes dépendantes, une séquence en 0.33 | 6,47 à 7,54 | 4,35 à 6,10 |
| Produit 256² répété | 1,16 à 1,54 | 2,27 à 2,42 |
| Puissance répétée | 1,16 à 1,69 | 3,03 à 3,59 |
| Résolution répétée | 2,53 à 5,01 | 3,40 à 4,67 |
| Produit modifié | 0,93 à 1,00 | 0,96 à 1,02 |
| FFT modifiée | 0,94 à 0,98 | 0,91 à 0,97 |
| Second membre modifié | 0,96 à 0,99 | 0,99 à 1,05 |

Les essais défavorables restent dans le rapport. La SVD native donne 0,73 à 0,89 et le scalaire natif 0,71 à 0,92. Le lot initial entraîne davantage l’adaptateur de la 0.32, qui reçoit 16 requêtes par passage. Pour contrôler cet effet, le [banc actuel](bench-033.cjs) place la séquence à la fin. Pour reproduire exactement les trois campagnes, utiliser le [script d’origine](https://github.com/MariusYvard/matlab-free-vscode/blob/c660434/docs/bench-033.cjs). Le manifeste de chaque campagne donne les empreintes des paquets. Les distributions sont conservées sans retrait des valeurs extrêmes.

Le pic RSS est mesuré séparément avec GNU time sur Node et 80 produits répétés. Sur le premier serveur, le test natif passe de 69 048 à 68 980 Kio et le portable de 86 364 à 86 592 Kio. Ce maximum ne somme pas les mémoires simultanées du processus Node et du processus Rust. Aucune économie mémoire générale n’est établie.

### Rejouer

Le [workflow de comparaison](../.github/workflows/compare-vsix.yml) demande les identifiants de deux builds de main dont l’étape Linux a réussi. Le téléchargement reste possible pendant la rétention des artefacts. Après extraction manuelle, exécuter `node docs/bench-033.cjs ancien/extension/out nouveau/extension/out native` ou remplacer `native` par `wasm` pour deux VSIX portables. Installer les dépendances de développement avec `npm ci` dans extension au préalable. Pour le rapport, exécuter `python docs/report-033.py references 49784065856=campagne1 49784600994=campagne2 49784619232=campagne3` avec les dossiers d’artefacts extraits.

Les binaires du banc proviennent de la révision moteur `91f1d72`. La commande de palette ajoutée ensuite appelle la même API de séquence. Le temps de rendu de ses figures n’entre dans aucune des mesures.

## Version 0.32.0 du 16 décembre 2026

[Références MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49777616548) · [Rapport interactif](performances-0.32.0.html) · [Données](benchmark-0.32.0.json)

Sur le [banc Linux avec MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49777616548), le **mode automatique** obtient une médiane inférieure à MATLAB sur **1 script sur 7**. Le natif forcé obtient le même score. Le moteur Rust seul devance MATLAB sur 6 scripts sur 7. La simulation est mesurée séparément. Ces résultats portent sur les scripts et le matériel testés.

Les **133 sorties de référence** respectent les tolérances sur **86 237 valeurs**. Le contrôle porte sur le moteur en ligne de commande, l’édition portable, le mode natif et le mode automatique sous Linux x64 et Windows x64. Les huit scénarios chronométrés vérifient séparément 112 834 valeurs.

### Serveur Linux x64 · Intel(R) Xeon(R) 6975P-C

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif | Auto |
|---|---:|---:|---:|---:|---:|
| Produit 128 × 128 | 0,342 | 0,318 | 0,741 | 0,417 | 0,417 |
| Produit 256 × 256 | 1,513 | 1,439 | 3,430 | 1,778 | 1,826 |
| Puissance 32 | 0,073 | 0,114 | 0,310 | 0,183 | 0,195 |
| FFT | 0,182 | 0,142 | 0,430 | 0,245 | 0,247 |
| Filtrage | 0,374 | 0,264 | 0,472 | 0,427 | 0,386 |
| SVD | 0,108 | 0,022 | 0,157 | 0,113 | 0,111 |
| Échelon | 1,492 | 0,159 | 0,308 | 0,256 | 0,257 |
| Simulation | 57,640 | 0,035 | 0,267 | 0,164 | 0,163 |

Sur la réponse à un échelon, le mode automatique prend 0,257 ms contre 1,492 ms pour MATLAB. Sur les six autres scripts, MATLAB garde l’avantage face à l’extension. Le premier essai de FFT en automatique sous Linux donnait 0,417 ms avec WebAssembly. Le nouvel essai atteint 0,247 ms en natif contre 0,430 ms pour le portable sur le même serveur. Pour les huit scénarios de ce banc Linux x64, le mode automatique sélectionne le natif. Les deux colonnes donnent les temps de deux exécutions distinctes. Les durées sont des médianes en millisecondes après cinq essais de chauffe et 31 mesures par scénario. On réutilise une session par cas. La SVD répétée peut réutiliser son spectre. Les temps VSIX incluent la communication avec le worker. Le rendu VS Code est exclu. Simulink prépare le modèle et collecte les résultats, tandis que le worker reçoit un système déjà analysé.

Sur une affectation scalaire, les médianes de démarrage sont de 34,000 ms en portable, 24,177 ms en natif et 34,410 ms en automatique. À chaud, elles sont respectivement de 0,022, 0,089, 0,042 ms.

### Windows x64 · mêmes scripts, sessions distinctes

| Essai | Portable | Natif | Auto | Moteur choisi |
|---|---:|---:|---:|---|
| Produit 128 × 128 | 1,009 | 1,430 | 1,074 | WebAssembly |
| Produit 256 × 256 | 4,543 | 3,956 | 4,164 | Natif |
| Puissance 32 | 0,651 | 0,937 | 0,445 | WebAssembly |
| FFT | 0,648 | 0,966 | 0,638 | WebAssembly |
| Filtrage | 0,719 | 1,247 | 0,762 | WebAssembly |
| SVD | 0,284 | 0,433 | 0,282 | Natif |
| Échelon | 0,464 | 0,707 | 0,463 | WebAssembly |
| Simulation | 0,444 | 0,417 | 0,354 | Natif |

Sur une affectation scalaire, les médianes de démarrage sont de 53,125 ms en portable, 88,901 ms en natif et 52,515 ms en automatique. À chaud, elles sont respectivement de 0,081, 0,181, 0,095 ms.

La série Windows utilise les [entrées du premier banc](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49774700115) et le même protocole de 31 mesures. Les modes sont exécutés successivement. Un même moteur peut donc donner des temps différents en automatique et en mode fixe. Le poste est partagé. Les valeurs MATLAB proviennent du serveur Linux uniquement. Les vérifications imposent la même forme, des valeurs finies et une erreur inférieure ou égale à `2e-9 + 2e-7 × abs(référence)`.

### Contrôle Windows des trois modes, six ordres de passage

| Scénario | Portable | Natif | Auto | Séries où le natif devance le portable |
|---|---:|---:|---:|---:|
| Démarrage | 57,010 | 91,823 | 55,006 | 0/6 |
| Calcul scalaire à chaud | 0,149 | 0,233 | 0,097 | 1/6 |
| Produit 128 × 128 | 1,087 | 1,490 | 1,037 | 0/6 |
| Produit 256 × 256 | 4,865 | 4,273 | 4,196 | 5/6 |
| Puissance 32 | 0,549 | 0,984 | 0,578 | 0/6 |
| FFT | 0,659 | 0,837 | 0,670 | 1/6 |
| Filtrage | 0,841 | 1,250 | 0,816 | 1/6 |
| SVD | 0,392 | 0,281 | 0,317 | 6/6 |
| Échelon | 0,529 | 0,725 | 0,536 | 1/6 |
| Simulation | 0,538 | 0,445 | 0,446 | 4/6 |

Les six permutations de l’ordre des trois modes sont testées. Pour les huit cas qui ont servi au réglage, le mode automatique choisit celui des deux moteurs qui obtient la meilleure médiane en mode fixe. Les temps du mode automatique peuvent cependant dépasser ceux du meilleur mode fixe, en particulier sur la SVD. Chaque série comporte 31 mesures à chaud par cas et 11 pour le démarrage. Le tableau donne les médianes de toutes les mesures. La comparaison de modes s’appuie sur ces séries, moins sensibles à l’ordre des essais. Les tests de régression dans le rapport comparent aussi la 0.31 et la 0.32 par séries alternées. Des vérifications d’installation et d’interface ont pu s’exécuter pendant cette comparaison. Les fluctuations entre deux séries ne suffisent pas à attribuer un gain ou une perte à un changement de code.

Sur le portable, la première comparaison de FFT isolée passe de 0,383 à 0,417 ms. La répétition sans installation en parallèle donne 0,164 et 0,170 ms. Pour le natif, cette répétition donne 0,423 et 0,324 ms. Les deux versions contiennent le même module WebAssembly (SHA-256 vérifié). Dans le test direct sans communication avec le worker, les médianes de FFT sont de 0,093 et 0,093 ms. La variation de durée avec le worker n’indique donc pas à elle seule une régression dans le calcul Rust.

Pour rejouer le mode automatique, utilisez la commande `node test/perf/worker.cjs CHEMIN_WORKER DOSSIER_SORTIE MODELE_SLX auto` sur un VSIX natif extrait. Les entrées et dépendances sont décrites dans [le workflow](../.github/workflows/numerical.yml). Le worker vérifie le moteur sélectionné à la fin de chaque scénario. Les chronométrages ne déclenchent aucun essai sur les scripts de l’utilisateur.

## Version 0.31.0 du 16 décembre 2026

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49768220365) · [Rapport interactif](performances-0.31.0.html) · [Données](benchmark-0.31.0.json)

### MATLAB R2025b et moteurs Rust sur le même serveur Linux

Sur ce serveur Linux, Rust seul obtient une médiane inférieure à MATLAB sur les sept scripts. Avec les échanges du VSIX natif, les deux produits matriciels, le filtrage et la réponse à un échelon restent plus rapides (4 sur 7). MATLAB devance le VSIX natif sur la puissance, la FFT et la SVD. La SVD répétée peut réutiliser les valeurs singulières. Le serveur de la 0.31 utilise un AMD EPYC, celui de la 0.30 utilisait un Intel Xeon. Les durées Linux ne permettent donc pas d’isoler l’effet de la mise à jour entre les deux campagnes. Ce classement ne démontre aucune supériorité générale. La simulation utilise des préparations différentes et reste hors classement. Les temps sont en millisecondes après cinq passages de chauffe et 31 mesures, hors rendu graphique. Processeur du serveur Linux — AMD EPYC 9V74 80-Core Processor.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit 128 × 128 | 0,677 | 0,393 | 0,965 | 0,524 |
| Produit 256 × 256 | 3,170 | 1,766 | 3,768 | 2,180 |
| Puissance 32 | 0,182 | 0,137 | 0,405 | 0,272 |
| FFT | 0,314 | 0,171 | 0,531 | 0,330 |
| Filtrage | 0,685 | 0,294 | 0,577 | 0,484 |
| SVD | 0,158 | 0,032 | 0,265 | 0,205 |
| Échelon | 1,688 | 0,221 | 0,473 | 0,387 |
| Simulation | 71,727 | 0,049 | 0,346 | 0,266 |

### Windows, mêmes scripts et deux éditions de la 0.31

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 78,655 | 157,546 | 0/6 |
| Calcul scalaire à chaud | 0,125 | 0,267 | 0/6 |
| Produit 128 × 128 | 1,264 | 1,571 | 3/6 |
| Produit 256 × 256 | 6,623 | 4,489 | 5/6 |
| Puissance 32 | 0,609 | 0,941 | 0/6 |
| FFT | 0,718 | 0,913 | 1/6 |
| Filtrage | 0,974 | 1,428 | 0/6 |
| SVD | 0,589 | 0,483 | 3/6 |
| Échelon | 0,631 | 0,873 | 1/6 |
| Simulation | 0,655 | 0,503 | 3/6 |

### Windows, durée de quatre appels à l’API de la 0.31

| Édition Windows | Quatre démarrages | Une session | Facteur |
|---|---:|---:|---:|
| Native | 628,476 | 158,272 | 3,97 × |
| Portable | 276,786 | 68,601 | 4,03 × |

Onze séries alternées après un essai de chauffe, en millisecondes. Chaque mesure inclut le démarrage et quatre scripts scalaires, avec quatre espaces indépendants ou un espace partagé. Les résultats des quatre appels sont vérifiés après chaque série. Cette mesure compare deux méthodes de la même version. Une session partagée conserve les variables et doit être fermée après usage. Le script de mesure utilise les dépendances de développement de l’extension et les workers extraits des VSIX.

### Windows, comparaison avec la 0.30

Les colonnes indiquent les médianes en millisecondes des workers déjà lancés, puis le rapport ancien temps / nouveau temps. Au-dessus de 1 la 0.31 est plus rapide. L’ordre alterne entre les deux éditions sur cinq séries de 31 mesures après cinq passages de chauffe chacune. Les petites différences dépendent de la charge du poste Windows.

Sous Windows, le rapport entre les temps médians de la 0.30 et de la 0.31 donne les facteurs suivants. Une valeur supérieure à 1 indique un calcul plus rapide sur cette campagne.

| VSIX Windows | Produit 128 × 128 | Produit 256 × 256 | Puissance 32 |
|---|---:|---:|---:|
| Portable | 1,30 × | 1,43 × | 1,52 × |
| Natif | 1,00 × | 0,97 × | 1,43 × |

Chaque comparaison alterne cinq séries de 31 appels par version après échauffement. Le poste n’était pas réservé au benchmark. La vérification d’installation de VS Code se poursuivait en arrière-plan. En natif, le produit 256 × 256 prend 4,752 ms contre 4,626 ms. La SVD portable sur entrée modifiée passe de 0,373 à 0,461 ms lors d’une première campagne, puis de 0,499 à 0,503 ms lors de la seconde. La première baisse de performances ne se répète donc pas avec la même amplitude.

| Scénario | Natif 0.30 → 0.31 | Facteur | Portable 0.30 → 0.31 | Facteur |
|---|---:|---:|---:|---:|
| FFT avec signal modifié | 0,623 → 0,629 | 0,99 × | 0,450 → 0,436 | 1,03 × |
| SVD avec matrice modifiée | 0,465 → 0,483 | 0,96 × | 0,373 → 0,461 | 0,81 × |
| FFT avec signal identique | 0,530 → 0,547 | 0,97 × | 0,362 → 0,414 | 0,87 × |
| 64 FFT de 1 000 points | 0,685 → 0,677 | 1,01 × | 1,299 → 1,378 | 0,94 × |
| Welch | 0,758 → 0,771 | 0,98 × | 0,787 → 0,816 | 0,97 × |
| Lecture de source | 0,543 → 0,533 | 1,02 × | 0,335 → 0,372 | 0,90 × |
| Produit 128 × 128 | 1,566 → 1,560 | 1,00 × | 1,692 → 1,304 | 1,30 × |
| Produit 256 × 256 | 4,626 → 4,752 | 0,97 × | 8,380 → 5,878 | 1,43 × |
| Puissance 32 | 1,312 → 0,920 | 1,43 × | 0,922 → 0,608 | 1,52 × |
| FFT | 0,861 → 0,871 | 0,99 × | 0,817 → 0,784 | 1,04 × |
| Filtrage | 1,464 → 1,440 | 1,02 × | 1,047 → 1,142 | 0,92 × |
| SVD | 0,439 → 0,438 | 1,00 × | 0,653 → 0,600 | 1,09 × |
| Échelon | 0,885 → 0,839 | 1,06 × | 0,782 → 0,822 | 0,95 × |
| Export MAT | 4,292 → 4,346 | 0,99 × | 1,906 → 1,875 | 1,02 × |
| Import MAT | 4,532 → 4,313 | 1,05 × | 4,623 → 4,710 | 0,98 × |

### Seconde campagne sous Windows

Une seconde exécution des cas isolés et des entrées modifiées utilise les mêmes fichiers VSIX.

| Scénario | Natif 0.30 → 0.31 | Facteur | Portable 0.30 → 0.31 | Facteur |
|---|---:|---:|---:|---:|
| FFT isolée | 0,355 → 0,378 | 0,94 × | 0,424 → 0,405 | 1,05 × |
| FFT avec signal modifié | 0,625 → 0,643 | 0,97 × | 0,426 → 0,440 | 0,97 × |
| SVD avec matrice modifiée | 0,563 → 0,570 | 0,99 × | 0,499 → 0,503 | 0,99 × |

### FFT sans worker

Le test charge directement les deux modules WebAssembly dans Node. Chaque série comporte 21 paires de 64 calculs après échauffement. On change le premier échantillon avant chaque FFT de 8 192 points. L’interpréteur, la transaction et la création de la réponse JSON restent compris. On compare les fichiers MAT finaux hors chronométrage. Les chiffres ci-dessous sont les médianes des temps moyens par calcul en millisecondes.

| Ordre de chargement | 0.30 | 0.31 |
|---|---:|---:|
| 0.30 puis 0.31 | 0,091 | 0,079 |
| 0.31 puis 0.30 | 0,104 | 0,105 |
| 0.30 puis 0.31 à nouveau | 0,101 | 0,103 |

Une série supplémentaire face à la 0.29 donne 0,207 ms pour la 0.29 et 0,098 ms pour la 0.31. Le plus grand écart absolu mesuré sur les sorties des quatre essais directs vaut 0.

### Protocole

Les comparaisons entre versions excluent le démarrage du worker et la lecture des fichiers. Les résultats MAT finaux sont comparés en dehors du chronométrage. Les lignes avec données modifiées changent un coefficient avant chaque appel et incluent cette écriture. Les scénarios historiques FFT et SVD incluent la génération des données. Dans le cas SVD, le même tableau est recréé à chaque passage. Le test modifié force une nouvelle décomposition.

Pour reproduire la comparaison, extraire les deux VSIX de même plateforme dans deux répertoires et exécuter ces commandes à la racine du dépôt. Remplacer `native` par `wasm` pour les éditions portables. Python avec NumPy et SciPy permet de comparer les fichiers MAT lorsque leurs octets diffèrent.

```sh
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native isolated
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native changing
node docs/bench-session.cjs nouveau/extension/out native
node docs/bench-wasm-fft.cjs ancien/extension/out/mfv_core.wasm nouveau/extension/out/mfv_core.wasm
```

## Version 0.30.0 du 16 décembre 2026

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49758531090) · [Rapport interactif](performances-0.30.0.html) · [Données](benchmark-0.30.0.json)

### MATLAB R2025b et moteurs Rust sur le même serveur Linux

Sur le serveur Linux, Rust seul obtient une médiane inférieure à MATLAB sur 2 des sept scripts. Le VSIX natif, échanges compris, devance MATLAB sur la réponse à un échelon (0,310 ms contre 1,477 ms). MATLAB est plus rapide sur les six autres scripts, dont la FFT (0,168 ms contre 0,307 ms pour le VSIX natif). La SVD répétée peut réutiliser les valeurs singulières. Les conditions du serveur diffèrent d’une exécution à l’autre. Ce classement ne démontre aucune supériorité générale. La simulation utilise des préparations différentes et reste hors classement. Les temps sont en millisecondes après cinq passages de chauffe et 31 mesures, hors rendu graphique. Processeur du serveur Linux — Intel(R) Xeon(R) 6973P-C.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit 128 × 128 | 0,335 | 0,399 | 0,943 | 0,522 |
| Produit 256 × 256 | 1,429 | 1,691 | 4,842 | 2,046 |
| Puissance 32 | 0,074 | 0,279 | 0,587 | 0,352 |
| FFT | 0,168 | 0,223 | 0,374 | 0,307 |
| Filtrage | 0,340 | 0,368 | 0,435 | 0,551 |
| SVD | 0,105 | 0,025 | 0,184 | 0,233 |
| Échelon | 1,477 | 0,180 | 0,303 | 0,310 |
| Simulation | 52,536 | 0,038 | 0,222 | 0,216 |

### Windows, mêmes scripts et deux éditions de la 0.30

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 49,840 | 98,458 | 0/6 |
| Calcul scalaire à chaud | 0,048 | 0,192 | 0/6 |
| Produit 128 × 128 | 0,964 | 1,354 | 1/6 |
| Produit 256 × 256 | 5,522 | 3,625 | 6/6 |
| Puissance 32 | 0,693 | 1,094 | 0/6 |
| FFT | 0,582 | 0,721 | 1/6 |
| Filtrage | 0,643 | 1,241 | 0/6 |
| SVD | 0,312 | 0,271 | 3/6 |
| Échelon | 0,435 | 0,715 | 1/6 |
| Simulation | 0,398 | 0,283 | 5/6 |

### Windows, durée de quatre appels à l’API de la 0.30

| Édition Windows | Quatre démarrages | Une session | Facteur |
|---|---:|---:|---:|
| Native | 381,070 | 102,334 | 3,72 × |
| Portable | 194,821 | 50,135 | 3,89 × |

Onze séries alternées après un essai de chauffe, en millisecondes. Chaque mesure inclut le démarrage et quatre scripts scalaires, avec quatre espaces indépendants ou un espace partagé. Les résultats des quatre appels sont vérifiés après chaque série. Cette mesure compare deux méthodes de la même version. Une session partagée conserve les variables et doit être fermée après usage. Le script de mesure utilise les dépendances de développement de l’extension et les workers extraits des VSIX.

### Windows, comparaison avec la 0.29

Les colonnes indiquent les médianes en millisecondes des workers déjà lancés, puis le rapport ancien temps / nouveau temps. Au-dessus de 1 la 0.30 est plus rapide. L’ordre alterne entre les deux éditions sur cinq séries de 31 mesures après cinq passages de chauffe chacune. Les petites différences dépendent des conditions de mesure. Le poste n’était pas réservé aux benchmarks. La CLI de VS Code poursuivait la vérification d’installation en arrière-plan. Les cas moins rapides incluent la SVD native sur matrice modifiée lors de la première campagne (0,369 à 0,390 ms). La seconde donne 0,353 à 0,355 ms. Le premier écart ne se confirme donc pas à la même amplitude.

| Scénario | Natif 0.29 → 0.30 | Facteur | Portable 0.29 → 0.30 | Facteur |
|---|---:|---:|---:|---:|
| FFT avec signal modifié | 0,461 → 0,430 | 1,07 × | 0,273 → 0,204 | 1,34 × |
| SVD avec matrice modifiée | 0,369 → 0,390 | 0,95 × | 0,338 → 0,311 | 1,09 × |
| FFT avec signal identique | 0,246 → 0,262 | 0,94 × | 0,219 → 0,144 | 1,52 × |
| 64 FFT de 1 000 points | 0,446 → 0,416 | 1,07 × | 1,858 → 0,671 | 2,77 × |
| Welch | 0,597 → 0,565 | 1,06 × | 0,734 → 0,311 | 2,36 × |
| Lecture de source | 0,339 → 0,287 | 1,18 × | 0,204 → 0,201 | 1,01 × |
| Produit 128 × 128 | 1,260 → 1,260 | 1,00 × | 0,915 → 0,887 | 1,03 × |
| Produit 256 × 256 | 3,603 → 3,501 | 1,03 × | 5,980 → 5,981 | 1,00 × |
| Puissance 32 | 1,187 → 1,184 | 1,00 × | 0,474 → 0,484 | 0,98 × |
| FFT | 0,661 → 0,667 | 0,99 × | 0,395 → 0,300 | 1,31 × |
| Filtrage | 1,167 → 1,199 | 0,97 × | 0,445 → 0,418 | 1,07 × |
| SVD | 0,245 → 0,244 | 1,01 × | 0,145 → 0,149 | 0,97 × |
| Échelon | 0,614 → 0,590 | 1,04 × | 0,257 → 0,269 | 0,96 × |
| Export MAT | 3,214 → 3,229 | 1,00 × | 0,738 → 0,741 | 1,00 × |
| Import MAT | 3,374 → 3,243 | 1,04 × | 2,858 → 2,757 | 1,04 × |

### Seconde campagne sous Windows

Une seconde exécution des cas isolés et des entrées modifiées utilise les mêmes fichiers VSIX. Sur la FFT de 8 192 points avec un échantillon modifié à chaque appel, le VSIX portable passe de 0,273 à 0,204 ms (1,34 ×) puis de 0,226 à 0,172 ms (1,32 ×) sous Windows. Chaque campagne comporte cinq séries de 31 appels par version. Pour 64 FFT de 1 000 points, les facteurs atteignent 2,77 × et 2,88 ×. Le gain est plus faible en natif sur le signal modifié (1,07 × puis 1,05 ×).

| Scénario | Natif 0.29 → 0.30 | Facteur | Portable 0.29 → 0.30 | Facteur |
|---|---:|---:|---:|---:|
| FFT isolée | 0,473 → 0,465 | 1,02 × | 0,229 → 0,152 | 1,50 × |
| FFT avec signal modifié | 0,389 → 0,371 | 1,05 × | 0,226 → 0,172 | 1,32 × |
| SVD avec matrice modifiée | 0,353 → 0,355 | 1,00 × | 0,218 → 0,201 | 1,08 × |

### FFT sans worker

Le test charge directement les deux modules WebAssembly dans Node. Chaque série comporte 21 paires de 64 calculs après échauffement. On change le premier échantillon avant chaque FFT de 8 192 points. L’interpréteur, la transaction et la création de la réponse JSON restent compris. On compare les fichiers MAT finaux hors chronométrage. Les chiffres ci-dessous sont les médianes des temps moyens par calcul en millisecondes.

| Ordre de chargement | 0.29 | 0.30 |
|---|---:|---:|
| 0.29 puis 0.30 | 0,109 | 0,053 |
| 0.30 puis 0.29 | 0,150 | 0,072 |
| 0.29 puis 0.30 à nouveau | 0,146 | 0,074 |

Une série supplémentaire face à la 0.28 donne 0,132 ms pour la 0.28 et 0,066 ms pour la 0.30. Le plus grand écart absolu mesuré sur les sorties des quatre essais directs vaut 0.

### Protocole

Les comparaisons entre versions excluent le démarrage du worker et la lecture des fichiers. Les résultats MAT finaux sont comparés en dehors du chronométrage. Les lignes avec données modifiées changent un coefficient avant chaque appel et incluent cette écriture. Les scénarios historiques FFT et SVD incluent la génération des données. Dans le cas SVD, le même tableau est recréé à chaque passage. Le test modifié force une nouvelle décomposition.

Pour reproduire la comparaison, extraire les deux VSIX de même plateforme dans deux répertoires et exécuter ces commandes à la racine du dépôt. Remplacer `native` par `wasm` pour les éditions portables. Python avec NumPy et SciPy permet de comparer les fichiers MAT lorsque leurs octets diffèrent.

```sh
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native isolated
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native changing
node docs/bench-session.cjs nouveau/extension/out native
node docs/bench-wasm-fft.cjs ancien/extension/out/mfv_core.wasm nouveau/extension/out/mfv_core.wasm
```

## Version 0.29.0 du 15 décembre 2026

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49599752205) · [Rapport interactif](performances-0.29.0.html) · [Données](benchmark-0.29.0.json)

### MATLAB R2025b et moteurs Rust sur le même serveur Linux

Sur le serveur Linux, Rust seul obtient une médiane inférieure à MATLAB sur 6 des sept scripts. Avec les échanges du VSIX natif, 3 scripts sur 7 restent plus rapides, à savoir le produit 256 × 256, le filtrage et la réponse à un échelon. La SVD répétée bénéficie de la réutilisation des valeurs singulières. Les conditions du serveur diffèrent d’une exécution à l’autre. Ce classement ne prouve ni une accélération générale ni une progression par rapport au classement de la 0.28. La simulation utilise des préparations différentes et reste hors classement. Les temps sont en millisecondes après cinq passages de chauffe et 31 mesures, hors rendu graphique. Processeur du serveur Linux — AMD EPYC 7763 64-Core Processor.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit 128 × 128 | 0,673 | 0,446 | 1,223 | 0,772 |
| Produit 256 × 256 | 3,055 | 1,971 | 6,409 | 2,854 |
| Puissance 32 | 0,178 | 0,189 | 0,690 | 0,524 |
| FFT | 0,321 | 0,180 | 0,804 | 0,392 |
| Filtrage | 0,684 | 0,324 | 0,610 | 0,531 |
| SVD | 0,165 | 0,035 | 0,291 | 0,244 |
| Échelon | 1,929 | 0,242 | 0,521 | 0,419 |
| Simulation | 69,188 | 0,050 | 0,374 | 0,316 |

### Windows, mêmes scripts et deux éditions de la 0.29

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 90,255 | 183,630 | 0/6 |
| Calcul scalaire à chaud | 0,247 | 0,489 | 2/6 |
| Produit 128 × 128 | 1,954 | 2,684 | 3/6 |
| Produit 256 × 256 | 10,043 | 6,748 | 5/6 |
| Puissance 32 | 2,322 | 2,780 | 2/6 |
| FFT | 1,427 | 1,220 | 3/6 |
| Filtrage | 1,801 | 2,094 | 2/6 |
| SVD | 0,495 | 0,621 | 0/6 |
| Échelon | 1,071 | 1,293 | 2/6 |
| Simulation | 0,696 | 0,714 | 4/6 |

### Windows, durée de quatre appels à l’API de la 0.29

| Édition Windows | Quatre démarrages | Une session | Facteur |
|---|---:|---:|---:|
| Native | 731,600 | 166,475 | 4,39 × |
| Portable | 807,801 | 193,774 | 4,17 × |

Onze séries alternées après un essai de chauffe, en millisecondes. Chaque mesure inclut le démarrage et quatre scripts scalaires, avec quatre espaces indépendants ou un espace partagé. Les résultats des quatre appels sont vérifiés après chaque série. Cette mesure compare deux méthodes de la même version. Une session partagée conserve les variables et doit être fermée après usage. Le script de mesure utilise les dépendances de développement de l’extension et les workers extraits des VSIX.

### Windows, comparaison avec la 0.28

Les colonnes indiquent les médianes en millisecondes des workers déjà lancés, puis le rapport ancien temps / nouveau temps. Au-dessus de 1 la 0.29 est plus rapide. L’ordre alterne entre les deux éditions sur cinq séries de 31 mesures après cinq passages de chauffe chacune. Les petites différences dépendent des conditions de mesure.

| Scénario | Natif 0.28 → 0.29 | Facteur | Portable 0.28 → 0.29 | Facteur |
|---|---:|---:|---:|---:|
| FFT avec signal modifié | 0,503 → 0,521 | 0,97 × | 0,363 → 0,365 | 0,99 × |
| SVD avec matrice modifiée | 0,439 → 0,441 | 1,00 × | 0,285 → 0,312 | 0,91 × |
| FFT avec signal identique | 0,593 → 0,619 | 0,96 × | 5,681 → 12,672 | 0,45 × |
| 64 FFT de 1 000 points | 3,880 → 3,673 | 1,06 × | 7,059 → 6,258 | 1,13 × |
| Welch | 0,956 → 0,979 | 0,98 × | 1,443 → 1,460 | 0,99 × |
| Lecture de source | 1,737 → 2,050 | 0,85 × | 0,290 → 0,293 | 0,99 × |
| Produit 128 × 128 | 1,340 → 1,326 | 1,01 × | 1,440 → 1,552 | 0,93 × |
| Produit 256 × 256 | 3,717 → 3,699 | 1,00 × | 8,126 → 7,910 | 1,03 × |
| Puissance 32 | 1,584 → 1,623 | 0,98 × | 1,586 → 1,325 | 1,20 × |
| FFT | 1,104 → 1,065 | 1,04 × | 1,159 → 1,136 | 1,02 × |
| Filtrage | 1,561 → 1,561 | 1,00 × | 1,170 → 1,238 | 0,95 × |
| SVD | 0,605 → 0,586 | 1,03 × | 0,417 → 0,392 | 1,06 × |
| Échelon | 0,999 → 1,032 | 0,97 × | 8,735 → 7,817 | 1,12 × |
| Export MAT | 3,784 → 3,793 | 1,00 × | 4,773 → 5,162 | 0,92 × |
| Import MAT | 4,210 → 4,062 | 1,04 × | 4,630 → 4,706 | 0,98 × |

### Seconde campagne sous Windows

Une seconde exécution des cas isolés et des entrées modifiées utilise les mêmes fichiers VSIX. Sur un signal modifié, la FFT portable passe de 0,363 à 0,365 ms sur la première campagne et de 0,445 à 0,609 ms sur la seconde. Les écarts de temps changent de sens entre les mesures directes WebAssembly. Aucun gain stable n’est établi sur ce scénario.

| Scénario | Natif 0.28 → 0.29 | Facteur | Portable 0.28 → 0.29 | Facteur |
|---|---:|---:|---:|---:|
| FFT isolée | 0,458 → 0,461 | 0,99 × | 0,439 → 0,438 | 1,00 × |
| FFT avec signal modifié | 0,638 → 0,630 | 1,01 × | 0,445 → 0,609 | 0,73 × |
| SVD avec matrice modifiée | 0,598 → 0,610 | 0,98 × | 0,462 → 0,484 | 0,95 × |

### FFT sans worker

Le test charge directement les deux modules WebAssembly dans Node. Chaque série comporte 21 paires de 64 calculs après échauffement. On change le premier échantillon avant chaque FFT de 8 192 points. L’interpréteur, la transaction et la création de la réponse JSON restent compris. On compare les fichiers MAT finaux hors chronométrage. Les chiffres ci-dessous sont les médianes des temps moyens par calcul en millisecondes.

| Ordre de chargement | 0.28 | 0.29 |
|---|---:|---:|
| 0.28 puis 0.29 | 0,350 | 0,476 |
| 0.29 puis 0.28 | 0,457 | 0,384 |
| 0.28 puis 0.29 à nouveau | 0,364 | 0,354 |

### Protocole

Les comparaisons entre versions excluent le démarrage du worker et la lecture des fichiers. Les résultats MAT finaux sont comparés en dehors du chronométrage. Les lignes avec données modifiées changent un coefficient avant chaque appel et incluent cette écriture. Les scénarios historiques FFT et SVD incluent la génération des données. Dans le cas SVD, le même tableau est recréé à chaque passage. Le test modifié force une nouvelle décomposition.

Pour reproduire la comparaison, extraire les deux VSIX de même plateforme dans deux répertoires et exécuter ces commandes à la racine du dépôt. Remplacer `native` par `wasm` pour les éditions portables. Python avec NumPy et SciPy permet de comparer les fichiers MAT lorsque leurs octets diffèrent.

```sh
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native isolated
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native changing
node docs/bench-session.cjs nouveau/extension/out native
node docs/bench-wasm-fft.cjs ancien/extension/out/mfv_core.wasm nouveau/extension/out/mfv_core.wasm
```

## Version 0.28.0 du 15 décembre 2026

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49589843247) · [Rapport interactif](performances-0.28.0.html) · [Données](benchmark-0.28.0.json)

### MATLAB R2025b et moteurs Rust sur le même serveur Linux

Sur le serveur Linux, Rust seul devance MATLAB sur quatre des sept scripts en temps médian. En incluant les échanges du VSIX natif, seule la réponse à un échelon reste plus rapide que dans MATLAB. Ces mesures ne permettent pas de conclure à une supériorité générale. La simulation utilise des préparations différentes et reste hors classement. Les temps sont en millisecondes après cinq passages de chauffe et 31 mesures, hors rendu graphique. Processeur du serveur Linux — Intel(R) Xeon(R) 6973P-C.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit 128 × 128 | 0,367 | 0,384 | 1,018 | 0,582 |
| Produit 256 × 256 | 1,492 | 1,676 | 5,614 | 2,093 |
| Puissance 32 | 0,083 | 0,177 | 0,595 | 0,326 |
| FFT | 0,173 | 0,159 | 0,456 | 0,267 |
| Filtrage | 0,350 | 0,293 | 0,552 | 0,417 |
| SVD | 0,109 | 0,024 | 0,193 | 0,126 |
| Échelon | 1,511 | 0,171 | 0,310 | 0,271 |
| Simulation | 55,027 | 0,036 | 0,268 | 0,192 |

### Windows, mêmes scripts et deux éditions de la 0.28

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 66,846 | 132,483 | 0/6 |
| Calcul scalaire à chaud | 0,131 | 0,309 | 1/6 |
| Produit 128 × 128 | 1,524 | 1,702 | 2/6 |
| Produit 256 × 256 | 7,029 | 5,003 | 4/6 |
| Puissance 32 | 0,979 | 1,737 | 1/6 |
| FFT | 0,829 | 1,131 | 1/6 |
| Filtrage | 1,156 | 1,542 | 2/6 |
| SVD | 0,558 | 0,520 | 4/6 |
| Échelon | 0,785 | 0,951 | 2/6 |
| Simulation | 0,573 | 0,534 | 5/6 |

### Windows, comparaison avec la 0.27

Les colonnes indiquent les médianes en millisecondes des workers déjà lancés, puis le rapport ancien temps / nouveau temps. Au-dessus de 1 la 0.28 est plus rapide. L’ordre alterne entre les deux éditions sur cinq séries de 31 mesures après cinq passages de chauffe chacune. Les petites différences dépendent des conditions de mesure.

| Scénario | Natif 0.27 → 0.28 | Facteur | Portable 0.27 → 0.28 | Facteur |
|---|---:|---:|---:|---:|
| 16 scripts indépendants | 11,287 → 0,473 | 23,87 × | 1,941 → 0,240 | 8,10 × |
| Projet avec import des traces | 4,600 → 1,202 | 3,83 × | 3,100 → 1,401 | 2,21 × |
| FFT avec signal modifié | 0,713 → 0,676 | 1,05 × | 0,796 → 0,887 | 0,90 × |
| SVD avec matrice modifiée | 0,521 → 0,516 | 1,01 × | 0,579 → 0,617 | 0,94 × |
| FFT avec signal identique | 0,366 → 0,472 | 0,78 × | 0,847 → 0,795 | 1,07 × |
| 64 FFT de 1 000 points | 0,779 → 0,737 | 1,06 × | 3,841 → 3,690 | 1,04 × |
| Welch | 0,928 → 0,938 | 0,99 × | 1,521 → 1,457 | 1,04 × |
| Lecture de source | 0,622 → 0,621 | 1,00 × | 0,342 → 0,346 | 0,99 × |
| Produit 128 × 128 | 1,755 → 1,780 | 0,99 × | 4,453 → 4,431 | 1,01 × |
| Produit 256 × 256 | 4,337 → 4,318 | 1,00 × | 7,520 → 7,577 | 0,99 × |
| Puissance 32 | 1,431 → 1,377 | 1,04 × | 0,846 → 0,830 | 1,02 × |
| FFT | 0,906 → 0,893 | 1,01 × | 0,808 → 0,852 | 0,95 × |
| Filtrage | 1,323 → 1,355 | 0,98 × | 0,875 → 0,841 | 1,04 × |
| SVD | 0,590 → 0,418 | 1,41 × | 0,541 → 0,363 | 1,49 × |
| Échelon | 0,885 → 0,952 | 0,93 × | 0,587 → 0,554 | 1,06 × |
| Export MAT | 4,035 → 4,086 | 0,99 × | 1,167 → 1,153 | 1,01 × |
| Import MAT | 6,842 → 6,546 | 1,05 × | 3,610 → 3,593 | 1,00 × |

### Seconde campagne sous Windows

Une seconde exécution des cas isolés et des entrées modifiées utilise les mêmes fichiers VSIX. Le sens de l’écart change pour la FFT isolée et la SVD portable à données modifiées. La FFT portable avec changement de signal est plus lente sur les deux campagnes. La dispersion ne permet pas de promettre un gain général pour la FFT.

| Scénario | Natif 0.27 → 0.28 | Facteur | Portable 0.27 → 0.28 | Facteur |
|---|---:|---:|---:|---:|
| FFT isolée | 0,707 → 0,649 | 1,09 × | 1,830 → 2,445 | 0,75 × |
| FFT avec signal modifié | 0,638 → 0,652 | 0,98 × | 0,519 → 0,723 | 0,72 × |
| SVD avec matrice modifiée | 0,580 → 0,564 | 1,03 × | 1,185 → 0,995 | 1,19 × |

Le test [check-nonlinear.py](check-nonlinear.py) vérifie séparément 12 systèmes à racine connue, avec des vecteurs ligne et colonne. La plus grande erreur absolue sur les racines est de 2,37 × 10⁻¹¹. Pour le relancer, passer le chemin de l’exécutable `mfv-core` en premier argument.

### Protocole

La simulation de projet regroupe cinq requêtes en une. Le lot remplace 16 appels séquentiels par un appel. Les tests comparent les réponses complètes à chaque tour et excluent la remise à zéro, le démarrage du worker et la lecture des fichiers. Les lignes avec données modifiées changent un coefficient avant chaque appel et incluent cette écriture. Les scénarios historiques FFT et SVD incluent la génération des données. Dans le cas SVD, le même tableau est recréé à chaque passage. Le test modifié force une nouvelle décomposition.

Pour reproduire la comparaison, extraire les deux VSIX de même plateforme dans deux répertoires et exécuter ces commandes à la racine du dépôt. Remplacer `native` par `wasm` pour les éditions portables. Python avec NumPy et SciPy permet de comparer les fichiers MAT lorsque leurs octets diffèrent.

```sh
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native isolated
node docs/bench-versions.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native changing
node docs/bench-ipc.cjs ancien/extension/out/worker.js nouveau/extension/out/worker.js native
```

## Version 0.27.0 du 15 décembre 2026

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49580833005) · [Rapport interactif](performances-0.27.0.html) · [Données](benchmark-0.27.0.json)

### MATLAB R2025b et moteurs Rust sur le même serveur Linux

Serveur Intel(R) Xeon(R) 6975P-C. Les temps médians sont en millisecondes. Les colonnes VSIX incluent la communication avec le worker et excluent le rendu de VS Code. Sur les sept scripts, Rust seul devance MATLAB dans 6 cas et le worker natif dans 1 cas. La simulation utilise des chemins de préparation différents et reste hors classement.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit 128 × 128 | 0,348 | 0,342 | 1,048 | 0,481 |
| Produit 256 × 256 | 1,524 | 1,482 | 4,986 | 2,095 |
| Puissance 32 | 0,076 | 0,154 | 0,550 | 0,268 |
| FFT | 0,186 | 0,149 | 0,575 | 0,244 |
| Filtrage | 0,374 | 0,270 | 0,450 | 0,388 |
| SVD | 0,112 | 0,106 | 0,443 | 0,206 |
| Échelon | 1,504 | 0,159 | 0,296 | 0,247 |
| Simulation | 64,984 | 0,031 | 0,265 | 0,169 |

### Résolution creuse sous Windows

Le contrôle indépendant [check-sparse.py](check-sparse.py) construit des matrices tridiagonales de 8, 1 000 et 25 000 inconnues et compare la CLI à SciPy. Pour le plus grand cas (74 998 coefficients), l’écart absolu maximal de la résolution directe sur deux seconds membres est de 5,56 × 10⁻¹⁷ au plus. Le gradient conjugué converge en 15 itérations avec un résidu relatif de 3,09 × 10⁻¹¹. Ces trois essais complètent le banc MATLAB. Relancez-les depuis la racine avec `python docs/check-sparse.py` après compilation de la CLI en mode release.

### Comparaison directe des versions sous Windows

Chaque rapport divise le temps de la 0.26 par celui de la 0.27. Au-dessus de 1, la 0.27 est plus rapide. Les cinq séries alternent l’ordre des deux versions et conservent 31 mesures chacune après cinq appels de chauffe. Les médianes incluent les échanges. Les résultats MAT sont comparés en dehors du chronométrage. Les écarts proches de 1 sont sensibles à la charge de la machine.

| Scénario | Natif 0.26 | Natif 0.27 | Rapport | Portable 0.26 | Portable 0.27 | Rapport |
|---|---:|---:|---:|---:|---:|---:|
| Produit 128 × 128 | 1,622 | 1,639 | 0,99× | 1,656 | 1,526 | 1,08× |
| Produit 256 × 256 | 5,107 | 5,057 | 1,01× | 9,825 | 9,324 | 1,05× |
| Puissance 32 | 1,800 | 1,923 | 0,94× | 1,202 | 1,315 | 0,91× |
| FFT | 1,120 | 1,143 | 0,98× | 0,989 | 1,062 | 0,93× |
| Filtrage | 1,602 | 1,558 | 1,03× | 1,403 | 1,454 | 0,97× |
| SVD | 2,823 | 2,512 | 1,12× | 1,545 | 2,186 | 0,71× |
| Échelon | 2,547 | 2,243 | 1,14× | 1,550 | 1,665 | 0,93× |
| Export MAT | 7,308 | 6,834 | 1,07× | 2,062 | 2,092 | 0,99× |
| Import MAT | 7,978 | 7,946 | 1,00× | 4,016 | 3,980 | 1,01× |

Sous Windows, le moteur natif peut à nouveau répartir un produit de 256 × 256 sur quatre threads au maximum. Sur les autres systèmes natifs, le seuil de parallélisation reste à 24 millions de multiplications. Les variations du processeur et de la charge de la machine influencent aussi les résultats.

### FFT et transmission de source sous Windows

Les données sont déjà en mémoire pour ces trois calculs spectraux. La FFT seule reprend le signal de 8 192 points du script complet. Welch traite 32 768 échantillons avec une fenêtre de Hamming de longueur 512 et un recouvrement de 256. Le dernier scénario envoie un commentaire ASCII de 64 000 caractères suivi d’une affectation. Il comprend le codage, le transport, l’analyse et la réponse du moteur. Les deux versions envoient la source brute. Il ne mesure pas la résolution de fichiers externes.

| Scénario | Natif 0.26 | Natif 0.27 | Rapport | Portable 0.26 | Portable 0.27 | Rapport |
|---|---:|---:|---:|---:|---:|---:|
| FFT seule | 0,305 | 0,407 | 0,75× | 10,230 | 9,134 | 1,12× |
| 64 FFT de 1 000 points | 0,810 | 0,738 | 1,10× | 3,831 | 3,885 | 0,99× |
| Welch | 0,970 | 1,000 | 0,97× | 8,165 | 7,871 | 1,04× |
| Envoi du script | 2,774 | 2,653 | 1,05× | 1,644 | 1,307 | 1,26× |

Pour les FFT natives par colonnes, la médiane de la 0.27 est plus basse sur cinq séries sur cinq. Pour le produit natif 256 × 256, elle est plus basse sur trois séries sur cinq. La FFT native isolée et la SVD portable sont plus lentes sur les cinq séries. Ces résultats incluent les échanges et n’isolent pas le coût des noyaux numériques. La forte variation des temps entre les campagnes Windows limite les comparaisons entre tableaux.

### Deux éditions de la 0.27.0 sur le poste Windows

Les [six séries alternées](bench-workers.py) utilisent les sorties MATLAB comme référence et inversent l’ordre des éditions à chaque série. Chaque cellule donne la médiane de 186 mesures en ms, sauf le démarrage (66 créations avec une première requête). La dernière colonne compare les médianes de chaque paire de séries. Ce banc est indépendant de la comparaison avec la version antérieure.

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 142,704 | 365,374 | 0/6 |
| Calcul scalaire à chaud | 0,241 | 0,609 | 2/6 |
| Produit 128 × 128 | 1,780 | 8,255 | 1/6 |
| Produit 256 × 256 | 20,651 | 17,189 | 4/6 |
| Puissance 32 | 2,871 | 6,312 | 2/6 |
| FFT | 3,193 | 3,289 | 3/6 |
| Filtrage | 2,247 | 7,890 | 2/6 |
| SVD | 1,050 | 2,990 | 2/6 |
| Échelon | 4,352 | 3,614 | 3/6 |
| Simulation | 1,113 | 0,686 | 5/6 |

Les 111 sorties de parité et les huit résultats chronométrés sont comparés sans réinterpolation, avec une tolérance absolue de 2 × 10⁻⁹ et relative de 2 × 10⁻⁷. Les dimensions doivent coïncider et les valeurs être finies.

Pour reproduire la comparaison de versions, extraire les VSIX de confiance sous `avant` et `apres`. Installer Python, NumPy et SciPy pour les contrôles numériques puis utiliser Node 24. Remplacer `native` par `wasm` pour les paquets portables. Pour la comparaison des éditions, extraire les dossiers `test/parity` et `test/perf` de l’artefact GitHub sous `reference`.

```sh
node docs/bench-versions.cjs avant/extension/out/worker.js apres/extension/out/worker.js native
node docs/bench-versions.cjs avant/extension/out/worker.js apres/extension/out/worker.js native isolated
python docs/bench-workers.py portable/extension/out/worker.js natif/extension/out/worker.js reference mesures.json
```

## Version 0.26.0 du 15 décembre 2026

[Exécution de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49572494130) · [Rapport interactif](performances-0.26.0.html) · [Données](benchmark-0.26.0.json)

### MATLAB R2025b et moteurs Rust sur le même serveur Linux

Serveur AMD EPYC 9V45 96-Core Processor. Les temps médians sont en millisecondes. Les colonnes VSIX incluent la communication avec le worker et excluent le rendu de VS Code. Sur les sept scripts, Rust seul devance MATLAB dans 5 cas et le worker natif dans 3 cas. La simulation utilise des chemins de préparation différents et reste hors classement.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit 128 × 128 | 0,377 | 0,295 | 0,875 | 0,440 |
| Produit 256 × 256 | 1,792 | 1,100 | 4,017 | 1,527 |
| Puissance 32 | 0,105 | 0,114 | 0,438 | 0,240 |
| FFT | 0,180 | 0,121 | 0,354 | 0,190 |
| Filtrage | 0,571 | 0,224 | 0,489 | 0,292 |
| SVD | 0,100 | 0,101 | 0,338 | 0,167 |
| Échelon | 1,091 | 0,149 | 0,272 | 0,206 |
| Simulation | 61,288 | 0,028 | 0,226 | 0,131 |

### Comparaison directe des versions sous Windows

Chaque rapport divise le temps de la 0.25 par celui de la 0.26. Au-dessus de 1, la 0.26 est plus rapide. Les cinq séries alternent l’ordre des deux versions et conservent 31 mesures chacune après cinq appels de chauffe. Les médianes incluent les échanges. Les résultats MAT sont comparés en dehors du chronométrage. Les écarts proches de 1 sont sensibles à la charge de la machine.

| Scénario | Natif 0.25 | Natif 0.26 | Rapport | Portable 0.25 | Portable 0.26 | Rapport |
|---|---:|---:|---:|---:|---:|---:|
| Produit 128 × 128 | 1,482 | 1,471 | 1,01× | 1,420 | 1,311 | 1,08× |
| Produit 256 × 256 | 4,283 | 4,729 | 0,91× | 6,833 | 6,751 | 1,01× |
| Puissance 32 | 1,322 | 1,306 | 1,01× | 1,064 | 0,982 | 1,08× |
| FFT | 1,058 | 1,015 | 1,04× | 0,778 | 0,750 | 1,04× |
| Filtrage | 1,316 | 1,303 | 1,01× | 0,895 | 0,896 | 1,00× |
| SVD | 0,488 | 0,498 | 0,98× | 0,592 | 0,646 | 0,92× |
| Échelon | 0,723 | 0,714 | 1,01× | 0,552 | 0,590 | 0,94× |
| Export MAT | 3,256 | 3,182 | 1,02× | 1,019 | 1,013 | 1,01× |
| Import MAT | 3,370 | 3,225 | 1,04× | 10,892 | 10,062 | 1,08× |

La 0.26 relève le seuil de parallélisation des produits réels. Pour le produit 256 × 256 mesuré ici, la 0.25 peut utiliser plusieurs threads et la 0.26 travaille sur un seul thread. Le temps médian de ce produit augmente en natif sur cette série Windows. Les données ne permettent pas d’attribuer tous les écarts à ce changement.

### FFT et transmission de source sous Windows

Les données sont déjà en mémoire pour ces trois calculs spectraux. La FFT seule reprend le signal de 8 192 points du script complet. Welch traite 32 768 échantillons avec une fenêtre de Hamming de longueur 512 et un recouvrement de 256. Le dernier scénario envoie un commentaire ASCII de 64 000 caractères suivi d’une affectation. Il comprend le codage, le transport, l’analyse et la réponse du moteur. Il ne mesure pas la résolution de fichiers externes.

| Scénario | Natif 0.25 | Natif 0.26 | Rapport | Portable 0.25 | Portable 0.26 | Rapport |
|---|---:|---:|---:|---:|---:|---:|
| FFT seule | 0,305 | 0,279 | 1,10× | 0,431 | 0,424 | 1,02× |
| 64 FFT de 1 000 points | 0,645 | 0,722 | 0,89× | 4,626 | 2,566 | 1,80× |
| Welch | 0,828 | 0,776 | 1,07× | 3,379 | 1,672 | 2,02× |
| Envoi du script | 0,653 | 0,506 | 1,29× | 0,374 | 0,299 | 1,25× |

### Deux éditions de la 0.26.0 sur le poste Windows

Les [six séries alternées](bench-workers.py) utilisent les sorties MATLAB comme référence et inversent l’ordre des éditions à chaque série. Chaque cellule donne la médiane de 186 mesures en ms, sauf le démarrage (66 créations avec une première requête). La dernière colonne compare les médianes de chaque paire de séries. Ce banc est indépendant de la comparaison avec la version antérieure.

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 64,277 | 114,883 | 0/6 |
| Calcul scalaire à chaud | 0,152 | 0,356 | 1/6 |
| Produit 128 × 128 | 1,377 | 1,594 | 2/6 |
| Produit 256 × 256 | 6,749 | 4,709 | 5/6 |
| Puissance 32 | 0,870 | 1,474 | 1/6 |
| FFT | 0,804 | 0,887 | 2/6 |
| Filtrage | 0,951 | 1,363 | 2/6 |
| SVD | 0,651 | 0,587 | 5/6 |
| Échelon | 0,648 | 0,863 | 3/6 |
| Simulation | 0,781 | 0,531 | 4/6 |

Les 97 sorties de parité et les huit résultats chronométrés sont comparés sans réinterpolation, avec une tolérance absolue de 2 × 10⁻⁹ et relative de 2 × 10⁻⁷. Les dimensions doivent coïncider et les valeurs être finies.

Pour reproduire la comparaison de versions, extraire les VSIX de confiance sous `avant` et `apres`. Installer Python, NumPy et SciPy pour les contrôles numériques puis utiliser Node 24. Remplacer `native` par `wasm` pour les paquets portables. Pour la comparaison des éditions, extraire les dossiers `test/parity` et `test/perf` de l’artefact GitHub sous `reference`.

```sh
node docs/bench-versions.cjs avant/extension/out/worker.js apres/extension/out/worker.js native
node docs/bench-versions.cjs avant/extension/out/worker.js apres/extension/out/worker.js native isolated legacy-project
python docs/bench-workers.py portable/extension/out/worker.js natif/extension/out/worker.js reference mesures.json
```

## Version 0.25.0 du 15 décembre 2026

[Rapport interactif](performances-0.25.0.html) · [Données](benchmark-0.25.0.json) · [Code testé](https://github.com/MariusYvard/matlab-free-vscode/commit/5a0ce9e845b9e9f38fb1057cced7fb7259ed0980)

### Comparaison sur le même serveur Linux

Le [banc R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49563225473) mesure les mêmes scripts sur Intel(R) Xeon(R) 6975P-C. Chaque temps est la médiane en millisecondes de 31 exécutions après cinq passages de chauffe. La colonne Rust seul mesure le calcul en processus. Les colonnes VSIX incluent la communication avec le worker et excluent l’affichage. La simulation MATLAB inclut aussi la préparation du modèle et la collecte des résultats. Elle est exclue du décompte des sept scripts.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit 128 × 128 | 0,342 | 0,334 | 0,886 | 0,549 |
| Produit 256 × 256 | 1,519 | 1,462 | 5,071 | 1,686 |
| Puissance 32 | 0,076 | 0,157 | 0,507 | 0,277 |
| FFT | 0,183 | 0,146 | 0,591 | 0,259 |
| Filtrage | 0,374 | 0,263 | 0,484 | 0,405 |
| SVD | 0,109 | 0,109 | 0,418 | 0,207 |
| Échelon | 1,515 | 0,264 | 0,301 | 0,254 |
| Simulation | 56,181 | 0,038 | 0,256 | 0,161 |

Sur sept scripts, le VSIX natif obtient une médiane inférieure à MATLAB sur la réponse à un échelon. Il devance le portable sur tous les scénarios. Les quatre colonnes sont mesurées sur le même serveur. Le serveur de la version 0.24.0 utilisait un autre processeur, ce qui empêche de déduire une évolution de vitesse à partir des deux bancs Linux. Les matrices sont générées dans les scripts chronométrés. Les deux nouveaux cas changent le périmètre depuis la 0.24.0. Ces mesures ne démontrent aucune supériorité générale.

### Comparaison entre versions sous Windows x64

Le [comparateur de versions](bench-versions.cjs) alterne les appels entre deux workers issus des VSIX locaux. Le poste utilise Node 24.22.2 et le moteur natif Windows GNU x64. Chaque cellule donne la médiane de 155 appels par version, en cinq séries de 31 mesures après cinq échauffements par série. Le rapport divise le temps de la 0.24.0 par celui de la 0.25.0. Une valeur supérieure à 1 indique une accélération. Le calcul du rapport précède l’arrondi. Les tests MAT emploient 131 072 doubles. Ils excluent l’accès au disque. Le comparateur vérifie les espaces de travail après chaque scénario, avec une comparaison numérique si les fichiers diffèrent.

| Scénario | Natif 0.24 | Natif 0.25 | Rapport | Portable 0.24 | Portable 0.25 | Rapport |
|---|---:|---:|---:|---:|---:|---:|
| Produit 128 × 128 | 1,400 | 1,375 | 1,02× | 1,166 | 1,177 | 0,99× |
| Produit 256 × 256 | 4,256 | 3,826 | 1,11× | 6,354 | 6,441 | 0,99× |
| Puissance 32 | 2,063 | 1,286 | 1,60× | 3,441 | 0,864 | 3,98× |
| FFT | 0,766 | 0,814 | 0,94× | 0,525 | 0,525 | 1,00× |
| Filtrage | 1,190 | 1,205 | 0,99× | 0,661 | 0,668 | 0,99× |
| SVD | 0,481 | 0,488 | 0,99× | 0,414 | 0,423 | 0,98× |
| Échelon | 0,864 | 0,841 | 1,03× | 0,409 | 0,416 | 0,98× |
| Export MAT | 4,560 | 3,630 | 1,26× | 1,677 | 0,868 | 1,93× |
| Import MAT | 4,631 | 3,726 | 1,24× | 3,097 | 3,107 | 1,00× |

Les gains les plus nets concernent la puissance et les exports MAT. Sur ce poste, la médiane de la FFT native augmente de 0,766 à 0,814 ms. Le script FFT portable reste proche de 0,525 ms. Les résultats proches de 1 peuvent varier avec la charge.

Les puissances utilisent des carrés successifs. Le chemin natif des grands produits réels répartit des colonnes indépendantes sur quatre threads au plus, à partir de 12 millions de multiplications élémentaires et 64 colonnes de sortie. Le produit 128 × 128 reste séquentiel. Les plans FFT natifs peuvent exploiter AVX sur les machines compatibles. Ces mesures incluent les échanges, allocations et variations de charge. Elles ne permettent pas d’isoler le gain de chaque optimisation.

### Deux éditions de la 0.25.0 sur le poste Windows

Les [six séries alternées](bench-workers.py) utilisent les sorties MATLAB comme référence et inversent l’ordre des éditions à chaque série. Chaque cellule donne la médiane de 186 mesures en ms, sauf le démarrage (66 créations avec une première requête). La dernière colonne compare les médianes de chaque paire de séries. Ce banc est indépendant de la comparaison avec la version antérieure.

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 58,130 | 98,826 | 0/6 |
| Calcul scalaire à chaud | 0,077 | 0,247 | 0/6 |
| Produit 128 × 128 | 1,323 | 1,500 | 0/6 |
| Produit 256 × 256 | 6,373 | 3,903 | 6/6 |
| Puissance 32 | 0,841 | 1,321 | 0/6 |
| FFT | 0,778 | 0,853 | 2/6 |
| Filtrage | 0,847 | 1,317 | 0/6 |
| SVD | 0,682 | 0,540 | 6/6 |
| Échelon | 0,547 | 0,827 | 0/6 |
| Simulation | 0,496 | 0,428 | 5/6 |

Les 89 sorties de parité et les huit résultats chronométrés sont comparés sans réinterpolation, avec une tolérance absolue de 2 × 10⁻⁹ et relative de 2 × 10⁻⁷. Les dimensions doivent coïncider et les valeurs être finies.

Pour reproduire la comparaison de versions, extraire les VSIX de confiance sous `avant` et `apres`. Installer Python, NumPy et SciPy pour les contrôles numériques puis utiliser Node 24. Remplacer `native` par `wasm` pour les paquets portables. Pour la comparaison des éditions, extraire les dossiers `test/parity` et `test/perf` de l’artefact GitHub sous `reference`.

```sh
node docs/bench-versions.cjs avant/extension/out/worker.js apres/extension/out/worker.js native
python docs/bench-workers.py portable/extension/out/worker.js natif/extension/out/worker.js reference mesures.json
```

## Version 0.24.0 du 15 décembre 2026

[Rapport interactif hors ligne](performances-0.24.0.html) · [Données](benchmark-0.24.0.json) · [Code testé](https://github.com/MariusYvard/matlab-free-vscode/commit/29c1415c0329a7fb3223e6bc887cfa4dd1de3aa8)

### Mesures face à MATLAB R2025b

Sur le [serveur Linux commun](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49556484698), les deux éditions et le moteur en ligne de commande valident **76 sorties sur 76**, soit 29 140 valeurs. Le banc couvre notamment huit modèles Simulink et Simscape. Les six mesures de performance contrôlent séparément 43 202 valeurs.

Les durées ci-dessous sont les médianes de 31 exécutions en millisecondes après cinq passages de chauffe. Les colonnes VSIX incluent la communication avec le worker et excluent l’affichage. La colonne Rust seul mesure le calcul dans le processus.

| Scénario | MATLAB | Rust seul | VSIX portable | VSIX natif |
|---|---:|---:|---:|---:|
| Produit matriciel | 0,676 | 0,522 | 1,318 | 0,991 |
| FFT | 0,304 | 0,185 | 1,004 | 0,348 |
| Filtrage | 0,619 | 0,337 | 0,649 | 0,526 |
| SVD | 0,182 | 0,136 | 0,663 | 0,336 |
| Échelon | 2,122 | 0,225 | 0,599 | 0,414 |
| Simulation | 65,232 | 0,046 | 0,459 | 0,246 |

Sur cette machine, le moteur Rust seul devance MATLAB sur les cinq scripts. Avec les échanges du worker, le natif devance le portable sur les six scénarios et MATLAB sur le filtrage et la réponse à un échelon.

Le coût de préparation et de collecte des sorties de la simulation diffère entre les moteurs. La simulation est donc présentée séparément du bilan des cinq scripts. Ces résultats ne démontrent aucune supériorité générale ni une compatibilité complète.

### Éditions Windows x64

Les [six séries alternées](bench-workers.py) emploient les deux VSIX Windows locaux (Rust x86_64-pc-windows-gnu) sur le même poste, avec Node 24.22.2. Chaque série comporte 31 appels mesurés après cinq passages de chauffe. Chaque cellule donne la médiane globale en ms de 186 mesures par moteur, sauf le démarrage qui utilise 66 créations de worker avec une première requête. La dernière colonne compare les médianes de chaque paire de séries.

| Scénario | Portable | Natif | Séries gagnées par le natif |
|---|---:|---:|---:|
| Démarrage | 43,587 | 80,144 | 0/6 |
| Calcul scalaire à chaud | 0,093 | 0,214 | 1/6 |
| Produit matriciel | 1,119 | 1,303 | 1/6 |
| FFT | 0,588 | 0,743 | 2/6 |
| Filtrage | 0,617 | 1,124 | 0/6 |
| SVD | 0,461 | 0,417 | 4/6 |
| Échelon | 0,446 | 0,668 | 0/6 |
| Simulation | 0,369 | 0,285 | 5/6 |

La communication avec le processus natif et le coût de lancement peuvent absorber le gain de calcul. Le natif favorise ici la SVD et la simulation. Les durées Windows et Linux proviennent de machines distinctes. Les résultats varient selon la charge.

### Contrôle des régressions du portable

Le [comparateur](../test/perf/compare.cjs) exécute alternativement deux workers sur le poste Windows, avec cinq séries de 31 mesures par version. Les 14 cas donnent les mêmes données MAT. En divisant la médiane de la 0.23.0 par celle de la 0.24.0 dans chaque série, puis en retenant la médiane de ces cinq rapports, le filtrage atteint 1,05× et le script FFT complet 1,02×. Des ralentissements persistent sur la FFT avec entrée déjà préparée (0,92×), le calcul scalaire dans un espace chargé (0,93×) et l’affectation (0,95×). Le test de réponse à un échelon atteint 0,97×. Les rapports proches de 1 sont sensibles au bruit de mesure.

Pour rejouer les essais, extraire les deux VSIX de confiance dans `portable` et `natif` et les répertoires `test/parity` et `test/perf` de l’artefact de référence sous `reference`. Avec Python, NumPy, SciPy et Node disponibles, lancer depuis la racine du dépôt la commande suivante.

```sh
python docs/bench-workers.py portable/extension/out/worker.js natif/extension/out/worker.js reference mesures.json
```

Le test exige que le moteur natif reste actif lors de chaque essai natif. Il compare les dimensions, rejette les valeurs non finies et vérifie chaque résultat avec une tolérance absolue de 2 × 10⁻⁹ et relative de 2 × 10⁻⁷.

## Version 0.23.0 du 15 décembre 2026

Le [rapport interactif](performances-0.23.0.html) s’ouvre hors ligne après téléchargement. Le sélecteur permet de passer du Worker au WebAssembly direct ou de comparer MATLAB et Rust sur un même serveur. Les graphiques proposent la médiane et le 95ᵉ percentile.

### Mesures alternées sur Windows

[Deux Workers extraits des VSIX](../test/perf/compare.cjs) sur Intel Core Ultra 7 258V, Node v24.22.2. Les durées incluent les messages, l’analyse du script et le calcul. Elles excluent le lancement et l’affichage. Chaque médiane regroupe dix séries de 31 appels par version, après cinq passages de chauffe par série. L’ordre alterne à chaque tour. Chaque version évalue les mêmes scripts. Le rapport divise le temps de la 0.22.0 par celui de la 0.23.0. Au-dessus de 1, le scénario est plus rapide en 0.23.0.

| Scénario | 0.22.0 en ms | 0.23.0 en ms | Rapport |
|---|---:|---:|---:|
| Calcul scalaire avec grand tableau en mémoire | 1,341 | 1,425 | 0,94 × |
| Affectation de 131 072 valeurs | 0,578 | 0,750 | 0,77 × |
| Création des entrées | 1,683 | 1,205 | 1,40 × |
| Produit seul 128 × 128 | 1,973 | 1,821 | 1,08 × |
| Produit de matrices 128 × 128 | 2,881 | 2,479 | 1,16 × |
| 256 produits 2 × 2 | 0,846 | 0,992 | 0,85 × |
| Produit 2 × 2 | 0,309 | 0,315 | 0,98 × |
| Produit rectangulaire | 0,566 | 0,550 | 1,03 × |
| Produit complexe | 0,379 | 0,363 | 1,04 × |
| FFT seule | 1,104 | 0,950 | 1,16 × |
| FFT de 8 192 points | 1,351 | 1,620 | 0,83 × |
| Filtre sur 16 384 points | 2,620 | 1,763 | 1,49 × |
| Valeurs singulières 40 × 40 | 1,745 | 1,738 | 1,00 × |
| Réponse à un échelon de 2 001 points | 1,222 | 1,169 | 1,04 × |

La préparation des matrices et le filtrage progressent dans neuf séries sur dix. Les quatre cas plus lents de la 0.22.0 ont des évolutions différentes. Le produit complet 128 × 128, la génération des entrées et le produit complexe progressent en médiane. Le calcul scalaire avec un grand tableau en mémoire reste plus lent via le Worker. La nouvelle sérialisation des métadonnées divise pourtant sa durée par deux dans le moteur seul.

Les médianes de l’affectation, des petits produits et du script FFT augmentent également via le Worker. La charge du poste a beaucoup varié. Les dix séries ont toutes été conservées. Lors de la campagne Windows séparée, la requête scalaire à chaud a atteint 52,3 ms en médiane. Ces variations empêchent d’attribuer tous les écarts au moteur.

Les fichiers MAT finaux sont identiques pour 8 scénarios sur 14. Les autres respectent les tolérances, avec un écart absolu maximal de 2.54e-13 sur les variables enregistrées. Les [temps individuels et empreintes des modules](benchmark-0.23.0.json) permettent d’examiner les variations entre séries.

### WebAssembly sans Worker

Le [test direct](../test/perf/direct.cjs) appelle les modules des deux mêmes paquets sans échange de messages. Il mesure le traitement de la requête et le calcul sur cinq séries de 31 lots alternés après cinq lots de chauffe par série. Chaque durée est ramenée à un appel. Le lot comporte 128 appels pour le petit produit, 8 pour la FFT seule et 4 pour les scripts FFT et filtre. Les six autres scénarios utilisent 64 appels pour le calcul scalaire, 32 pour le produit complexe, 8 pour la SVD et 4 pour les cas matriciels restants.

| Scénario | 0.22.0 en ms | 0.23.0 en ms | Rapport |
|---|---:|---:|---:|
| Calcul scalaire avec grand tableau en mémoire | 0,00985 | 0,00492 | 2,00 × |
| Création des entrées | 0,73743 | 0,33475 | 2,20 × |
| Produit de matrices 128 × 128 | 1,51278 | 1,11745 | 1,35 × |
| Produit seul 128 × 128 | 0,71630 | 0,72362 | 0,99 × |
| Produit complexe | 0,06638 | 0,06137 | 1,08 × |
| Valeurs singulières 40 × 40 | 0,30834 | 0,29278 | 1,05 × |
| Produit 2 × 2 | 0,00414 | 0,00240 | 1,73 × |
| FFT seule | 0,17219 | 0,17495 | 0,98 × |
| FFT de 8 192 points | 0,62100 | 0,44378 | 1,40 × |
| Filtre sur 16 384 points | 1,06733 | 0,52118 | 2,05 × |

Le calcul scalaire passe de 9,85 à 4,92 µs et le produit 2 × 2 de 4,14 à 2,40 µs. Les deux gains se retrouvent dans chacune des cinq séries. La FFT seule et la multiplication seule restent légèrement plus lentes en médiane. Leurs scripts complets progressent grâce à la génération des entrées.

### Comparaison avec MATLAB R2025b

Le [banc de référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49549406966) vérifie **76 sorties sur 76 et 29 140 valeurs** dans le moteur natif et le VSIX. Les nouveaux cas couvrent les fenêtres glissantes, les différences successives, les états d’un filtre, un train d’impulsions et un circuit alimenté en kilovolts avec sortie en millivolts. Les six scénarios chronométrés contrôlent séparément 43 202 valeurs.

Les trois moteurs tournent sur le même serveur Linux équipé d’un Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. Les cellules indiquent la médiane et le 95ᵉ percentile en millisecondes après cinq passages de chauffe, sur 31 mesures. Les scripts incluent la génération des entrées.

| Scénario | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,689 / 0,793 | 0,511 / 0,648 | 1,275 / 1,715 |
| FFT de 8 192 points | 0,299 / 0,330 | 0,186 / 0,196 | 0,591 / 1,100 |
| Filtre sur 16 384 points | 0,621 / 0,649 | 0,336 / 0,347 | 0,630 / 1,116 |
| Valeurs singulières 40 × 40 | 0,170 / 0,205 | 0,135 / 0,140 | 0,479 / 1,070 |
| Réponse à un échelon de 2 001 points | 2,052 / 2,301 | 0,230 / 0,238 | 0,444 / 0,630 |
| Simulation de 201 points | 59,976 / 65,077 | 0,047 / 0,052 | 0,422 / 0,784 |

Dans cette campagne, le moteur Rust natif obtient une médiane inférieure à celle de MATLAB sur les cinq scripts. Le VSIX est 4,62 fois plus rapide sur la réponse à un échelon et reste derrière MATLAB sur les quatre autres scripts. Le filtrage est proche, à 0,630 ms contre 0,621 ms. Ces résultats ne s’étendent pas à l’ensemble de MATLAB. Pour la simulation, Simulink inclut la préparation et la journalisation. MATLAB Free reçoit le modèle déjà extrait. La différence ne mesure donc pas la vitesse relative des solveurs.

### Reproduire sur des paquets décompressés

Depuis la racine du dépôt avec Node et un Python disposant de NumPy et SciPy, utiliser uniquement les modules de deux VSIX de confiance. Exécuter `compare.cjs` dix fois et `direct.cjs` cinq fois. Conserver les résultats séparément avant de regrouper les temps par scénario et par version. Les scripts écrivent le JSON sur la sortie standard.

```powershell
$env:MFV_COMPARE_PYTHON = (Get-Command python).Source
node test/perf/compare.cjs old/extension/out/worker.js new/extension/out/worker.js
node test/perf/direct.cjs old/extension/out/mfv_core.wasm new/extension/out/mfv_core.wasm
```

## Version 0.22.0 du 15 décembre 2026

Le [rapport interactif](performances-0.22.0.html) s’ouvre hors ligne après téléchargement. Le sélecteur permet de passer du Worker au WebAssembly direct ou de comparer MATLAB et Rust sur un même serveur. Les graphiques proposent la médiane et le 95ᵉ percentile.

### Mesures alternées sur Windows

[Deux Workers extraits des VSIX](../test/perf/compare.cjs) sur Intel Core Ultra 7 258V, Node v24.22.2. Les durées incluent les messages, l’analyse du script et le calcul. Elles excluent le lancement et l’affichage. Chaque médiane regroupe cinq séries de 31 appels par version, après cinq passages de chauffe par série. L’ordre alterne à chaque tour. Le rapport divise le temps de la 0.21.0 par celui de la 0.22.0. Au-dessus de 1, le scénario est plus rapide en 0.22.0.

| Scénario | 0.21.0 en ms | 0.22.0 en ms | Rapport |
|---|---:|---:|---:|
| Calcul scalaire avec grand tableau en mémoire | 0,292 | 0,301 | 0,97 × |
| Affectation de 131 072 valeurs | 0,179 | 0,159 | 1,13 × |
| Création des entrées | 1,177 | 1,267 | 0,93 × |
| Produit seul 128 × 128 | 1,134 | 1,104 | 1,03 × |
| Produit de matrices 128 × 128 | 1,771 | 1,796 | 0,99 × |
| 256 produits 2 × 2 | 0,705 | 0,487 | 1,45 × |
| Produit 2 × 2 | 0,221 | 0,201 | 1,10 × |
| Produit rectangulaire | 0,421 | 0,400 | 1,05 × |
| Produit complexe | 0,288 | 0,333 | 0,87 × |
| FFT seule | 0,876 | 0,632 | 1,39 × |
| FFT de 8 192 points | 1,603 | 1,215 | 1,32 × |
| Filtre sur 16 384 points | 1,827 | 1,493 | 1,22 × |
| Valeurs singulières 40 × 40 | 1,067 | 0,947 | 1,13 × |
| Réponse à un échelon de 2 001 points | 0,794 | 0,777 | 1,02 × |

Le script FFT, le filtre et la SVD progressent dans les cinq séries. La durée médiane du produit complexe augmente de 0,288 à 0,333 ms dans le Worker. En appelant le module directement, ce même calcul passe de 0,080 à 0,060 ms. Les résultats incluent des coûts différents et ne suffisent pas à attribuer l’écart aux messages seuls. Le calcul scalaire avec un grand tableau, la préparation des matrices et le produit avec entrées sont aussi plus lents en médiane dans le Worker. La charge du poste a varié entre les séries.

Les fichiers MAT finaux sont identiques pour 12 scénarios sur 14. Les autres respectent les tolérances, avec un écart absolu maximal de 1.72e-12 sur les variables enregistrées. Les [temps individuels et empreintes des modules](benchmark-0.22.0.json) permettent d’examiner les variations entre séries.

### WebAssembly sans Worker

Le [test direct](../test/perf/direct.cjs) appelle les modules des deux mêmes paquets sans échange de messages. Il mesure le traitement de la requête et le calcul sur 31 lots alternés après cinq lots de chauffe. Chaque durée est ramenée à un appel. Le lot comporte 128 appels pour le petit produit, 8 pour la FFT seule et 4 pour les scripts FFT et filtre. Un second passage reprend les entrées de `compare.cjs` pour isoler six autres scénarios. Il utilise 64 appels pour le calcul scalaire, 32 pour le produit complexe, 8 pour la SVD et 4 pour les autres mesures.

| Scénario | 0.21.0 en ms | 0.22.0 en ms | Rapport |
|---|---:|---:|---:|
| Produit 2 × 2 | 0,00723 | 0,00697 | 1,04 × |
| FFT seule | 0,34177 | 0,15158 | 2,25 × |
| FFT de 8 192 points | 0,90440 | 0,53128 | 1,70 × |
| Filtre sur 16 384 points | 1,13667 | 0,90863 | 1,25 × |
| Calcul scalaire avec grand tableau en mémoire | 0,00971 | 0,01116 | 0,87 × |
| Création des entrées | 0,62580 | 0,64312 | 0,97 × |
| Produit de matrices 128 × 128 | 1,34047 | 1,28520 | 1,04 × |
| Produit seul 128 × 128 | 0,71240 | 0,69565 | 1,02 × |
| Produit complexe | 0,08009 | 0,06039 | 1,33 × |
| Valeurs singulières 40 × 40 | 0,38939 | 0,26830 | 1,45 × |

### Comparaison avec MATLAB R2025b

Le [banc de référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49531278814) vérifie **65 sorties sur 65 et 20 648 valeurs** dans le moteur natif et le VSIX. Il couvre notamment la FFT, la SVD, les produits complexes, une rampe intégrée sous Simulink et une tension mesurée en millivolts sous Simscape. Les six scénarios chronométrés contrôlent séparément 43 202 valeurs.

Les trois moteurs tournent sur le même serveur Linux équipé d’un Intel(R) Xeon(R) 6975P-C. Les cellules indiquent la médiane et le 95ᵉ percentile en millisecondes après cinq passages de chauffe, sur 31 mesures. Les scripts incluent la génération des entrées.

| Scénario | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,344 / 0,367 | 0,459 / 0,537 | 1,093 / 1,695 |
| FFT de 8 192 points | 0,182 / 0,206 | 0,219 / 0,231 | 0,639 / 1,098 |
| Filtre sur 16 384 points | 0,370 / 0,391 | 0,531 / 0,551 | 0,767 / 0,948 |
| Valeurs singulières 40 × 40 | 0,110 / 0,143 | 0,105 / 0,116 | 0,460 / 0,613 |
| Réponse à un échelon de 2 001 points | 1,543 / 1,605 | 0,164 / 0,170 | 0,297 / 0,564 |
| Simulation de 201 points | 41,587 / 43,638 | 0,034 / 0,035 | 0,238 / 0,853 |

Sur ces mesures, le VSIX exécute la réponse à un échelon environ 5,2 fois plus vite que MATLAB. Le moteur Rust natif a aussi une médiane légèrement inférieure sur la SVD. MATLAB garde l’avantage sur le produit matriciel, la FFT et le filtre, ainsi que sur la SVD face au VSIX. Ces résultats ne démontrent pas une supériorité générale. Pour la simulation, Simulink inclut la préparation et la journalisation. MATLAB Free reçoit le modèle déjà extrait. La différence ne mesure donc pas la vitesse relative des solveurs.

### Reproduire sur des paquets décompressés

Depuis la racine du dépôt avec Node et un Python disposant de NumPy et SciPy, utiliser uniquement les modules de deux VSIX de confiance. Relancer la première comparaison cinq fois pour obtenir 155 temps par version. Les scripts écrivent le JSON sur la sortie standard. Pour les six scénarios WebAssembly complémentaires, remplacer la liste des cas de `direct.cjs` par les cas correspondants de `compare.cjs`, avec le nombre d’appels par lot indiqué ci-dessus en troisième argument et la préparation éventuelle en quatrième.

```powershell
$env:MFV_COMPARE_PYTHON = (Get-Command python).Source
node test/perf/compare.cjs old/extension/out/worker.js new/extension/out/worker.js
node test/perf/direct.cjs old/extension/out/mfv_core.wasm new/extension/out/mfv_core.wasm
```


## Version 0.21.0 du 15 décembre 2026

### Effet des optimisations dans VS Code

Le [banc comparatif](../test/perf/compare.cjs) charge deux Workers extraits des VSIX et alterne l’ordre de passage. Mesures sous Windows sur Intel Core Ultra 7 258V, Node v24.22.2. Les médianes regroupent cinq séries de 31 exécutions par version après cinq passages de chauffe par série. Le démarrage et le rendu graphique sont exclus. Un rapport supérieur à 1 indique un gain.

| Scénario | 0.20.1 en ms | 0.21.0 en ms | Rapport |
|---|---:|---:|---:|
| Produit 2 × 2 | 0,202 | 0,233 | 0,87 × |
| Calcul scalaire avec 262 144 valeurs en mémoire | 1,365 | 0,286 | 4,77 × |
| Affectation de 131 072 valeurs | 1,758 | 0,276 | 6,36 × |
| FFT seule, 8 192 points | 0,769 | 0,736 | 1,05 × |
| Script FFT complet | 1,441 | 1,483 | 0,97 × |
| Script de filtrage | 1,810 | 1,704 | 1,06 × |
| Produit réel seul, 128 × 128 | 1,307 | 1,124 | 1,16 × |
| Produit complexe, 48 × 32 × 32 | 0,378 | 0,320 | 1,18 × |
| Script matriciel complet | 2,077 | 1,909 | 1,09 × |
| Réponse à un échelon | 0,865 | 0,732 | 1,18 × |
| Script SVD | 0,935 | 0,914 | 1,02 × |

La copie à l’écriture évite de dupliquer toutes les valeurs d’un tableau à chaque affectation ou au début d’une transaction. Le type réel ou complexe est mémorisé jusqu’à la prochaine écriture. L’intérêt est particulièrement visible dans une session chargée. Les rapports proches de 1 peuvent varier avec la charge. Sur ces essais, le script FFT complet et la petite multiplication 2 × 2 ont des médianes plus élevées avec la 0.21.0. L’essai de FFT seule inclut les échanges avec le Worker et l’affectation du résultat.

Chaque série vérifie les sorties après le chronométrage. Sur 13 cas, 11 ont des fichiers MAT identiques. Les deux essais FFT utilisent le contrôle numérique complémentaire, avec un écart absolu maximal de 2.64e-13 entre les versions. Ce contrôle compare les variables, dimensions, types et valeurs avec les mêmes tolérances que le banc de référence MATLAB. [Échantillons et empreintes des modules](benchmark-0.21.0.json).

### Contrôle de la commande complète

Fast Anything 3.0.0 a vérifié 21 répétitions par groupe sur le même PC. Démarrage de Node et du Worker, création du tableau, 250 affectations `b = a`, export MAT et calcul de l’empreinte prennent ensemble **404,8 ms contre 838,1 ms** en médiane. Le facteur est de 2,07 avec un intervalle à 95 % de 1,79 à 2,63. Le fichier final a la même empreinte SHA-256. Le pic mémoire du processus baisse de 11,3 % sur cette commande. La taille du VSIX augmente de 1,26 à 1,59 Mo.

Pour reproduire, copier le [script de contrôle](bench-share.cjs) dans un dossier de test sous le nom `check.cjs`. Y placer `old/worker.js` et `old/mfv_core.wasm` du VSIX 0.20.1 et leurs homologues 0.21.0 dans `new`. Créer `entry.js` contenant `require("./old/worker.js")`. Depuis ce dossier, lancer `fast-anything scan --whole -- node check.cjs` puis `fast-anything prepare --native --focus entry.js`. Remplacer uniquement `old` par `new` dans le sélecteur de la copie d’essai, puis lancer `fast-anything verify --attempt a1 --runs 21` sur cette session.

### Comparaison avec MATLAB R2025b

Le [serveur de référence Linux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49523287194) exécute les trois moteurs sur Intel(R) Xeon(R) 6975P-C. Chaque cellule donne la médiane et le 95ᵉ percentile en millisecondes sur 31 passages après cinq passages de chauffe. Les six sorties finales respectent les tolérances sur 43 202 valeurs.

| Scénario | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,344 / 0,370 | 0,449 / 0,553 | 1,102 / 1,168 |
| FFT de 8 192 points | 0,182 / 0,198 | 0,245 / 0,258 | 0,971 / 1,298 |
| Filtre sur 16 384 points | 0,373 / 0,386 | 0,576 / 0,620 | 0,922 / 1,058 |
| Valeurs singulières 40 × 40 | 0,112 / 0,130 | 0,183 / 0,193 | 0,358 / 0,580 |
| Réponse à un échelon de 2 001 points | 1,520 / 1,592 | 0,159 / 0,178 | 0,334 / 0,603 |
| Simulation de 201 points | 55,363 / 57,710 | 0,032 / 0,033 | 0,250 / 0,837 |

Les scripts incluent la génération des entrées. Le test Simulink inclut la préparation et la journalisation du modèle. MATLAB Free mesure la simulation du système déjà extrait. Cette ligne ne permet pas de déduire une accélération du solveur. Les différences de machine et de charge interdisent d’utiliser les campagnes Linux successives pour chiffrer un gain entre versions.

### Reproduire sur deux VSIX décompressés

Avec Node et un Python disposant de NumPy et SciPy, exécuter depuis la racine du dépôt en PowerShell. Utiliser uniquement des modules de confiance. La variable indique quel interpréteur peut comparer les fichiers MAT lorsque les empreintes diffèrent. Si elle est absente, la comparaison exige des fichiers strictement identiques.

```powershell
$env:MFV_COMPARE_PYTHON = (Get-Command python).Source
node test/perf/compare.cjs old/extension/out/worker.js new/extension/out/worker.js > paired.json
```

## Version 0.20.1 du 15 décembre 2026

Deux versions du Worker ont exécuté les mêmes scripts sous Windows sur Intel Core Ultra 7 258V avec Node 24.22.2. Pour chaque cas, le [banc comparatif](../test/perf/compare.cjs) lance les deux versions, alterne leur ordre de passage et contrôle l’empreinte SHA-256 de chaque fichier MAT final. Les dix cas donnent des fichiers identiques. Les médianes regroupent cinq séries de 31 mesures par version après cinq passages de chauffe par série. Le démarrage et le rendu de VS Code sont exclus.

| Scénario | 0.20.0 en ms | 0.20.1 en ms | Rapport des médianes |
|---|---:|---:|---:|
| Produit seul, matrices réelles 128 × 128 | 6,746 | 1,528 | 4,42 × |
| Script complet, préparation des matrices comprise | 10,348 | 3,182 | 3,25 × |
| Script FFT, 8 192 points | 3,132 | 2,041 | 1,53 × |
| Script de filtrage, 16 384 points | 4,297 | 2,371 | 1,81 × |

Sur les cinq séries, le rapport des médianes du produit seul va de 1,94 à 4,68. La charge du poste a varié. Les scripts FFT et filtre profitent des optimisations de la génération du signal et des opérations sur vecteurs. Leurs mesures ne permettent pas d’attribuer un gain aux algorithmes FFT ou de filtrage pris isolément. L’essai complexe et la réponse à un échelon ne donnent pas de gain régulier.

### Vérification indépendante de la commande complète

Fast Anything 3.0.0 a validé une commande complète en 21 répétitions. Démarrage, script initial et 80 multiplications supplémentaires passent de 874,0 à 415,3 ms, soit 2,10 × (intervalle à 95 % de 1,84 à 2,38 ×). L’empreinte SHA-256 du fichier MAT est identique. Le pic mémoire varie de +0,12 %. La première série était trop bruitée pour conclure.

Le sélecteur de test charge soit le Worker 0.20.0, soit le Worker 0.20.1 de chaque VSIX décompressé. Le seul changement dans la copie d’essai est ce choix. Le contrôle porte sur l’empreinte imprimée du MAT final. Les tests de précision, les mesures par opération et la recette dans VS Code sont séparés. Le rapport mémoire est celui du processus mesuré, pas une mesure de la mémoire nécessaire aux matrices seules. L’outil de mesure reste extérieur au VSIX.

Pour reproduire avec deux VSIX de confiance extraits dans `old` et `new`, depuis la racine du dépôt, exécuter les commandes suivantes. La première écrit les mesures pour une série. Les deux autres produisent l’empreinte du scénario complet.

```sh
node test/perf/compare.cjs old/extension/out/worker.js new/extension/out/worker.js > paired.json
node test/perf/compare.cjs old/extension/out/worker.js
node test/perf/compare.cjs new/extension/out/worker.js
```

Pour reproduire le contrôle de bruit, préparer un dossier isolé contenant `compare.cjs`, `worker.cjs`, `matrix.m` depuis `test/perf` et deux dossiers `old` et `new` contenant chacun les fichiers `worker.js` et `mfv_core.wasm` du VSIX correspondant. Dans ce dossier, créer `entry.js` contenant `require("./old/worker.js")`. Avec Fast Anything 3.0.0 disponible, lancer `fast-anything scan --whole -- node compare.cjs entry.js` puis `fast-anything prepare --native --focus entry.js`. Remplacer `old` par `new` uniquement dans le sélecteur de la copie d’essai. Lancer `fast-anything verify --attempt a1 --runs 21` sur cette session. Les [mesures brutes](benchmark-0.20.1.json) incluent les échantillons, les empreintes des modules et les deux verdicts.

### Version 0.20.1 face à MATLAB R2025b

Le [serveur de référence Linux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49516091388) a exécuté les trois moteurs sur Intel(R) Xeon(R) 6975P-C. Chaque cellule donne la médiane et le 95ᵉ percentile en millisecondes sur 31 passages après cinq passages de chauffe. Les six sorties finales respectent les tolérances sur 43 202 valeurs.

| Scénario | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,344 / 0,361 | 0,529 / 0,553 | 1,226 / 1,678 |
| FFT de 8 192 points | 0,183 / 0,204 | 0,499 / 0,566 | 1,041 / 1,332 |
| Filtre sur 16 384 points | 0,375 / 0,391 | 0,678 / 0,720 | 1,126 / 1,768 |
| Valeurs singulières 40 × 40 | 0,108 / 0,146 | 0,245 / 0,255 | 0,470 / 0,995 |
| Réponse à un échelon de 2 001 points | 1,548 / 1,648 | 0,173 / 0,186 | 0,371 / 0,611 |
| Simulation de 201 points | 47,449 / 52,918 | 0,036 / 0,042 | 0,267 / 0,647 |

Les scripts incluent la génération des entrées. Le test Simulink inclut la préparation et la journalisation du modèle. MATLAB Free mesure la simulation du système déjà extrait. Cette ligne ne permet pas de déduire une accélération du solveur. Les différences entre deux serveurs ou campagnes Linux ne servent pas à calculer les rapports de vitesse entre versions.

## Archive · Performances de MATLAB Free 0.20.0

Essais du 15 décembre 2026 sur le [code du banc](https://github.com/MariusYvard/matlab-free-vscode/tree/027607d86e8255fb5ceea9a5ad81c77a31a8df70/test/perf). Les durées sont exprimées en millisecondes, sous la forme **médiane / 95ᵉ percentile**. Une valeur plus basse indique un délai plus court.

## Comparaison sur la même machine

Le [même serveur GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49512293675) a exécuté MATLAB R2025b, le binaire Rust optimisé et le worker extrait du VSIX sous Linux sur Intel(R) Xeon(R) 6975P-C. Chaque scénario comprend 5 passages de chauffe puis 31 mesures par moteur. Les trois moteurs ont produit des résultats conformes sur les six cas, soit 43 202 valeurs vérifiées par rapport à MATLAB sur la dernière exécution de chaque scénario.

| Scénario | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,345 / 0,368 | 8,099 / 8,179 | 4,473 / 4,548 |
| FFT de 8 192 points | 0,186 / 0,197 | 1,152 / 1,175 | 1,210 / 1,486 |
| Filtre sur 16 384 points | 0,374 / 0,396 | 1,754 / 1,837 | 1,797 / 2,814 |
| Valeurs singulières 40 × 40 | 0,112 / 0,150 | 0,281 / 0,291 | 0,631 / 0,771 |
| Échelon de 2 001 points | 1,516 / 1,616 | 0,175 / 0,191 | 0,513 / 0,892 |
| Simulink · 201 points | 43,511 / 47,237 | 0,034 / 0,034 | 0,252 / 0,748 |

### Où se situe l’écart ?

Sur cet essai, le script de produit matriciel prend environ 13 fois le temps de MATLAB dans le VSIX. Le script de FFT prend environ 6,5 fois son temps. Le calcul de réponse à un échelon est environ 3 fois plus rapide dans le VSIX. Ces chiffres incluent la construction des données et ne suffisent pas à attribuer l’écart à une bibliothèque ou à une opération isolée. Sur Windows, un essai complémentaire du VSIX donne 5,45 ms de médiane pour `answer=A*B;` avec les deux matrices déjà chargées, 1,52 ms pour leur construction seule et 6,49 ms pour le script entier. Les trois séries indépendantes incluent chacune une requête au worker. Elles ne s’additionnent pas directement.

## Sur Windows

Essai local sur Intel Core Ultra 7 258V, huit cœurs, Node 24.22.2. Les sorties WebAssembly ont été contrôlées par rapport au binaire Rust, puis les deux séries ont été comparées aux 43 202 valeurs MATLAB du serveur Linux. L’écart absolu maximal du VSIX est inférieur à 1,86 × 10⁻¹² sur cette série. Les mesures Windows et Linux correspondent à deux configurations matérielles distinctes.

| Scénario | Rust natif | VSIX |
|---|---:|---:|
| Produit de matrices 128 × 128 | 6,204 / 8,770 | 6,533 / 9,661 |
| FFT de 8 192 points | 2,253 / 3,465 | 1,893 / 2,981 |
| Filtre sur 16 384 points | 2,335 / 2,827 | 1,861 / 2,397 |
| Valeurs singulières 40 × 40 | 0,409 / 0,614 | 0,670 / 1,034 |
| Échelon de 2 001 points | 0,335 / 0,567 | 0,531 / 0,803 |
| Simulink · 201 points | 0,038 / 0,052 | 0,419 / 0,920 |

Le chargement d’un nouveau worker dans un processus Node déjà lancé, suivi du calcul de `a=1+1;`, prend 43,202 / 68,303 ms sur 11 essais. La même opération dans un worker déjà actif prend 0,052 / 0,149 ms sur 31 essais. La compilation WebAssembly peut profiter du cache de Node. Le démarrage de VS Code, l’activation de l’extension et le rendu des figures sont hors mesure.

### Volume des résultats de simulation

Le modèle `mfv_decay.slx` est chargé une fois. On garde le pas de 10 ms et on augmente la durée. La dernière courbe de chaque série est vérifiée contre `1,5 × (1 − exp(−2t))`. L’écart absolu maximal reste inférieur à 7,49 × 10⁻¹⁰.

| Échantillons | Médiane / p95 en ms | Taille JSON en octets |
|---:|---:|---:|
| 201 | 0,445 / 0,834 | 5269 |
| 2001 | 1,204 / 1,976 | 52112 |
| 10001 | 5,366 / 6,807 | 264699 |
| 20001 | 10,609 / 13,426 | 539690 |

## Interpréter les mesures

- Les scripts construisent leurs données dans la partie chronométrée. MATLAB évalue leur texte en mémoire. Rust inclut l’interprétation du script et le résumé de l’espace de travail. Le VSIX inclut aussi le passage de messages entre Node et le worker, ainsi que l’encodage et le décodage des résultats.
- Le SLX est lu avant chronométrage. Simulink exécute `sim` en mode normal à chaque passage, avec préparation du modèle et journalisation. Rust exécute le sous-ensemble de blocs qu’il prend en charge. Ces durées mesurent deux parcours utilisateur différents. Elles ne comparent pas isolément les intégrateurs.
- Le temps d’installation, les compilations, les écritures MAT de contrôle et le rendu graphique sont exclus. Le p95 sur 31 valeurs est une estimation sensible à la charge de la machine. Une seule session par plateforme ne suffit pas pour garantir un délai.
- Le banc compare les dimensions, les valeurs finies et une tolérance élémentaire absolue de 2 × 10⁻⁹ complétée par 2 × 10⁻⁷ fois la valeur absolue de référence. Les tests de performance et les [36 comparaisons de référence](rust.md#comparer-les-résultats-à-matlab) sont deux séries distinctes.

## Reproduire

Dans GitHub Actions, lancer **MATLAB and Simulink reference** sur `main`. Le workflow publie les durées brutes dans `test/perf/timings.json` avec les résultats MATLAB. Le banc fonctionne aussi localement avec le SLX issu de ce workflow, un VSIX de confiance décompressé, Node, Rust, Python, NumPy et SciPy.

```sh
mkdir -p results
cargo build --release --example timings --locked --manifest-path core/Cargo.toml
core/target/release/examples/timings results reference/test/parity/mfv_decay.slx
node test/perf/worker.cjs unpacked/extension/out/worker.js results reference/test/parity/mfv_decay.slx
python test/perf/report.py results
```

Le test local utilise Rust comme référence si `results` ne contient pas les sorties et les durées MATLAB. Utilisez un répertoire neuf pour éviter de mélanger plusieurs campagnes.
