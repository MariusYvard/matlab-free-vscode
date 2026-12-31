# Quinze écarts de valeur · résultats sur les six éditions

Le [rejeu complet](six-072.md) conserve les mêmes quinze écarts après comparaison des trois grilles. Les lignes ci-dessous gardent la numérotation des fichiers de référence. Les permutations ne modifient jamais le classement. Les colonnes de diagnostic résument les six fichiers MAT. Les composantes réelles et imaginaires par position sont dans residus-072.csv, avec des indices commençant à 1 et un parcours par colonne.

| Grille | Ligne | Expression | Diagnostic sur les six éditions |
|---|---:|---|---|
| 071 | 12654 | `hilbert(uint16([-Inf -257 -1 0 1 255 256 Inf NaN]))` | Rapport maximal des normes infinies de l’erreur et de la référence 2,275e-16. |
| 071 | 15966 | `hilbert(int32([-Inf -257 -1 0 1 255 256 Inf NaN]))` | Rapport maximal des normes infinies de l’erreur et de la référence 1,773e-16. |
| 071 | 16118 | `xcorr(int32([-Inf -257 -1 0 1 255 256 Inf NaN]),int32(3))` | Rapport maximal des normes infinies de l’erreur et de la référence 3,331e-16. |
| 071 | 16119 | `xcorr(int32([-Inf -257 -1 0 1 255 256 Inf NaN]),2)` | Rapport maximal des normes infinies de l’erreur et de la référence 3,331e-16. |
| 071 | 19278 | `hilbert(uint32([-Inf -257 -1 0 1 255 256 Inf NaN]))` | Rapport maximal des normes infinies de l’erreur et de la référence 2,546e-16. |
| 071 | 19430 | `xcorr(uint32([-Inf -257 -1 0 1 255 256 Inf NaN]),uint32(3))` | Rapport maximal des normes infinies de l’erreur et de la référence 2,843e-17. |
| 071 | 19431 | `xcorr(uint32([-Inf -257 -1 0 1 255 256 Inf NaN]),2)` | Rapport maximal des normes infinies de l’erreur et de la référence 2,843e-17. |
| 071 | 20035 | `roots([-3 -2 -1 0 1])` | Même ensemble à la tolérance du test. Écart maximal après permutation 1,047e-15. |
| 072 | 6985 | `roots(double([0 3 3 5 5 9]))` | Même ensemble à la tolérance du test. Écart maximal après permutation 4,915e-15. |
| 072 | 7094 | `roots(double([9;5;5;3;3;0]))` | Même ensemble à la tolérance du test. Écart maximal après permutation 2,537e-15. |
| 072 | 8012 | `roots(single([0 3 3 5 5 9]))` | Même ensemble à la tolérance du test. Écart maximal après permutation 7,468e-07. |
| 072 | 8121 | `roots(single([9;5;5;3;3;0]))` | Même ensemble à la tolérance du test. Écart maximal après permutation 2,546e-07. |
| 072 | 11319 | `roots(single([-5 -1 0 1 5]))` | Même ensemble à la tolérance du test. Écart maximal après permutation 5,998e-07. |
| 072 | 12083 | `roots(double([-5 -1 0 1 5]))` | Même ensemble à la tolérance du test. Écart maximal après permutation 1,776e-15. |
| 072 | 12307 | `cond(double([1 2;2 4;4 8]))` | MATLAB donne 2,307e+16 et les six éditions donnent +∞. |

## Incidence sur les scripts

- **Hilbert et autocorrélation.** Une petite erreur rapportée à la plus grande composante peut dépasser la tolérance sur une composante presque nulle. Le [contrôle des intermédiaires entiers](calcul-072.md) documente les écarts avec les sommes exactes. Revoir en priorité les comparaisons à zéro et les seuils sur des sorties locales.
- **Racines.** Un appariement de coût minimal entre valeurs complexes rapproche les deux listes dans les sept cas. Un script qui sélectionne la première racine ou enregistre un vecteur ordonné peut néanmoins obtenir une autre valeur.
- **Conditionnement.** La seconde colonne de la matrice vaut deux fois la première. Une valeur finie très élevée et l’infini déclenchent des branches différentes dans un test de finitude. Les deux sorties restent distinctes dans la grille.

Le programme residual.py fourni avec les scripts de contrôle produit cette table et le CSV à partir des seules archives de référence et des six séries de sorties.
