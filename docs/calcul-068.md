# Calcul scientifique · 0.68.0

## FFT après une à huit écritures

La session peut retenir un seul plan intermédiaire. Les entrées modifiées doivent appartenir à l’historique de la clé précédente et rester dans les bornes numériques de sécurité. Rupture de trace, transformation inverse ou taille inéligible entraînent un calcul normal. Une tentative d’admission exécute aussi la transformée complète et compare tous les coefficients bit à bit. Une divergence désactive cette décomposition pour la longueur rejetée.

| Voie | Décomposition | Coût et limites |
|---|---|---|
| x64 AVX et FMA | Puissances de deux entre 1 024 et 4 096. Une modification de l’échantillon j touche la colonne j modulo N/8 du premier étage. Les huit transformées restantes sont exécutées ensemble. | Jusqu’à 184 Kio retenus par session pour 4 096. Le plan du processeur peut refuser l’admission. |
| WASM SIMD | Longueurs impaires de 385 à 2 048 non divisibles par trois. Décomposition mixte, ou convolution de Bluestein sur puissance de deux si le plan le permet. | Le cas 1 025 utilise 25 × 41. Le cas 997 prépare une convolution de longueur 2 048. La recombinaison complète reste nécessaire. |
| ARM64 | Conservation de la stratégie NEON précédente | Les chiffres Apple Silicon et Linux ARM64 sont mesurés séparément. |

La réutilisation évite de corriger un spectre par additions successives, source possible de dérive. Le premier appel qui prépare un plan peut être plus lent. La modification d’un élément à la fois, la réécriture complète du signal et une transformée isolée sont trois charges distinctes. Les résultats du [rapport](performances-068.md) ne se généralisent pas entre elles.

## Traitement du signal

[Les 31 sorties](../test/parity/signal068_cases.m) comportent 221 valeurs. Le comparateur [vérifie formes, types et valeurs](../test/parity/signal068.py). Le facteur de gain optionnel est testé sur des cascades. Les paires conjuguées, les entrées à plusieurs colonnes, l’axe d’une matrice, les tenseurs réels et une entrée complexe font partie des essais. Les racines ne sont pas ordonnées par convention interne pour établir une parité textuelle. Le banc trie les composantes pour ses cas et vérifie aussi la reconstruction des coefficients.

- [sos2tf](https://www.mathworks.com/help/signal/ref/sos2tf.html) développe les coefficients de sections normalisées, avec gain optionnel.
- [sos2zp](https://www.mathworks.com/help/signal/ref/sos2zp.html) extrait les zéros, pôles et gain.
- [zp2tf](https://www.mathworks.com/help/signal/ref/zp2tf.html) admet plusieurs colonnes de zéros et un dénominateur commun. Le développement est borné et peut perdre de la précision pour les ordres élevés.
- [isstable](https://www.mathworks.com/help/signal/ref/isstable.html) accepte les formes de coefficients et de sections couvertes. Les objets digitalFilter et le format CTF restent hors champ.
- [sosfilt](https://www.mathworks.com/help/signal/ref/sosfilt.html) conserve le chemin en simple précision pour les entrées single. Les comparaisons numériques tolèrent le dernier arrondi.

Les essais MATLAB de la première génération ont montré une différence maximale de 2,38419 × 10⁻⁷ sur les deux sorties single. Les calculs indépendants SciPy diffèrent au plus de 5,56 × 10⁻¹⁷ sur le corpus local. Les deux résultats concernent des références distinctes.
