# Filtrage et corrélation 2D · 0.33.0

L’exemple [correlation_image.m](../examples/correlation_image.m) cherche un motif asymétrique sur une grille. Le maximum de la corrélation valide donne le coin supérieur gauche du motif, ligne 5 et colonne 8. Quatre vues comparent la scène, le motif tourné, les positions entièrement couvertes et la corrélation complète.

| Fonction | Périmètre du moteur Rust | Limites |
|---|---|---|
| [filter2](https://www.mathworks.com/help/matlab/ref/filter2.html) | `filter2(H,X)` ou `filter2(H,X,forme)`, matrices réelles ou complexes. Le noyau est retourné de 180° sans conjugaison. `same` par défaut, `full` et `valid` sur demande. | Zéros hors de la matrice. Si la zone valide est vide, le moteur renvoie `[]` sans conserver les dimensions de longueur nulle. |
| [xcorr2](https://www.mathworks.com/help/signal/ref/xcorr2.html) | `xcorr2(A,B)` conjugue B. `xcorr2(A)` calcule l’autocorrélation. Pour B de taille p × q, le décalage nul est à la position (p,q). | Corrélation complète sans normalisation, sur matrices réelles ou complexes. |
| [rot90](https://www.mathworks.com/help/matlab/ref/rot90.html) | Un quart de tour antihoraire par défaut. `rot90(A,k)` accepte un entier signé. Chaque page des tableaux numériques ou logiques tourne dans les deux premières dimensions. | Pas de rotation de cellules, de structures ni de texte. |
| [imfilter](https://www.mathworks.com/help/images/ref/imfilter.html) | Noyaux pairs et impairs, `same` ou `full`, corrélation par défaut ou `conv`. Bords constants, `replicate`, `symmetric` ou `circular`. | Images et noyaux réels finis 2D. La conversion vers les classes entières d’image et le filtrage multicanal restent hors couverture. |

Les calculs utilisent des tableaux denses en double précision, jusqu’à un million d’éléments par tableau. Les limites de travail sont de 50 millions de paires entrée × noyau pour les opérations fondées sur `conv2` et de 32 millions de paires sortie × noyau pour `imfilter`. Ces limites concernent aussi les éditions natives.

## Vérification

- Depuis la racine, `cargo test --locked --manifest-path core/Cargo.toml --test imaging` couvre les décalages, les alias, les données complexes, les erreurs, les grandes dimensions et les quatre vues de l’exemple.
- Après compilation de la CLI en mode release, `python test/parity/check_imaging.py` vérifie 12 sorties sur 274 valeurs avec NumPy et SciPy. La variable `MFV_CLI` permet de désigner une autre compilation locale.
- Le groupe [imaging.m](../test/parity/imaging.m) complète les références MATLAB R2025b du workflow numérique. Le comparateur exige ces nouvelles sorties par défaut. Pour rejouer uniquement les 133 sorties historiques avec les archives de la 0.32.0, définir `MFV_BASELINE_032=1` pour cet appel à [compare.py](../test/parity/compare.py).
