# Calcul scientifique · 0.69.0

## FFT sur signaux modifiés en session

La modification porte sur les mises à jour traçables d’un petit nombre d’échantillons. Un signal entièrement renouvelé exige une nouvelle préparation. Une FFT inverse, une longueur incompatible ou une trace inutilisable suivent une autre voie.

- **x64.** La [cascade AVX](../core/src/fourier/incremental/avx/cascade.rs) décompose le cas complexe 4 096 en 8 × 512. Une écriture invalide une bande modulo 32, puis une bande modulo 8. Le dernier étage produit les fréquences dans leur ordre final. La suppression d’une transposition complète de 4 096 nombres complexes ne signifie pas que le transfert au client disparaît.
- **ARM64 et portable SIMD.** Les [étages radix 4](../core/src/fourier/stages.rs) conservent les sous-branches pour 2 048 et 4 096 points. Une nouvelle valeur entraîne un recalcul depuis les échantillons, sans accumulation de corrections spectrales. La réutilisation dépend d’une comparaison bit à bit avec la transformation complète. En cas d’écart, la voie complète est conservée.
- **997 et 1 025.** Le premier est premier et le second impair composé. Les changements de la voie puissances de deux ne suffisent pas à attribuer un gain à ces longueurs. Les mesures de session et du worker comprennent des coûts différents.

La qualification combine les essais Rust, les contrôles de trames binaires des six éditions, les exécutions en ordre inversé et les [diagnostics complémentaires](performances-069.md). Le temps passé à relire les résultats peut influencer l’appel suivant via le ramasse-miettes même si la lecture a lieu hors chronomètre.

## Opérations selon une dimension

Le [module d’axes](../core/src/signal/axis.rs) parcourt les pages selon le stockage par colonnes. Pour la dimension d, le pas entre échantillons vaut le produit des tailles des dimensions précédentes. Les abscisses explicites peuvent être irrégulières, répétées ou décroissantes. L’aire élémentaire est la moyenne des deux ordonnées multipliée par la différence des abscisses. La version cumulée conserve la longueur et commence à zéro. Voir les signatures de [trapz](https://www.mathworks.com/help/matlab/ref/trapz.html) et [cumtrapz](https://www.mathworks.com/help/matlab/ref/cumtrapz.html).

La différence d’ordre n applique n passes bornées. Le RMS complexe utilise les modules au carré. Les prédicats logiques conservent les dimensions des tenseurs denses. Les formes vides de rang supérieur à deux ne sont pas représentables par la sentinelle 0 × 0 existante. Le moteur refuse ces sorties de diff. Les dimensions vides 2D et les très grandes amplitudes en RMS nécessitent des contrôles complémentaires.

## Mesures reproductibles

Le [jeu de calculs](../test/parity/signal069_cases.m) teste notamment les intégrales et différences sur trois dimensions, le RMS, des paramètres Weibull par défaut, des valeurs complexes de normpdf et des observations logiques. Le [comparateur](../test/parity/signal069.py) exige les clés, classes et formes attendues pour 43 sorties, 2 920 valeurs. Les tolérances absolues et relatives sont 3 × 10⁻¹² et 2 × 10⁻¹¹ en double, 6 × 10⁻⁷ et 2 × 10⁻⁶ en simple. Sur le CLI local face à SciPy/NumPy, l’écart absolu maximal atteint 1,46 × 10⁻¹¹. La référence MATLAB est un calcul séparé.

Les lois de probabilité implémentées restent un sous-ensemble des signatures, classes et domaines de la Statistics and Machine Learning Toolbox. Les bibliothèques propriétaires, leur code et leurs licences ne sont pas inclus dans les VSIX.
