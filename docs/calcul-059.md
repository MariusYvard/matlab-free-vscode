# Mémoire des produits et des FFT · MATLAB Free 0.59.0

## Pourquoi modifier ces deux chemins

Sur Windows, le [bilan 0.58](performances-058.md) relève une mémoire résidente médiane de 6,426 Mio après 200 produits à 32 lignes et 16 colonnes variables, contre 5,836 Mio en 0.57. L’écart englobe aussi le processus, les allocations temporaires et les pages conservées par l’allocateur. Les deux matrices préparées n’expliquent donc pas nécessairement les 0,590 Mio d’écart.

Pour la FFT complexe de 4 096 points, les cinq mesures natives isolées de la 0.58 favorisaient la lecture directe de RustFFT au P95. Pourtant, le P95 de la commande complète avec tubes montait de 85,1 % sous Windows et de 127,3 % sous Linux x64. La 0.59 garde cette lecture directe. Elle réduit le nombre de tampons nécessaires en distinguant les résultats encore visibles des sorties que le moteur peut réécrire.

## Produit réel à deux opérandes variables

Le [noyau de produit](../core/src/matrix/product.rs) sélectionne le chemin en fonction du nombre de colonnes modifiées dans B, du nombre de lignes de A et de son volume. Les conditions de dimensions, de type réel fini et les plafonds de la [0.58](calcul-058.md) continuent de s’appliquer.

| Cas | Traitement | Préparation conservée après succès |
|---|---|---|
| A seule modifiée | Recalcul des lignes | B |
| B seule modifiée | Recalcul des colonnes | A |
| A et B modifiées, 9 à 16 colonnes de B, A d’au moins 128 lignes et 16 384 coefficients | Recalcul des lignes puis des colonnes par groupes de 64 lignes | B |
| Autres modifications simultanées admissibles | Mise à jour des deux préparations | A et B |
| Dépassement des plafonds | Produit complet | Aucune préparation |

Le nouveau chemin traite les lignes avec l’ancienne B, puis recalcule les colonnes avec la nouvelle A et la nouvelle B, intersections comprises. Pour le second passage, il convertit au plus 64 lignes de A à la fois et réutilise le même tampon jusqu’à la fin du produit. Le dernier groupe peut être incomplet. Seules ses lignes valides alimentent la sortie. Chaque produit scalaire conserve sa dimension intérieure et son ordre de réduction. Il n’y a pas d’addition d’incréments aux résultats précédents.

Pour A et B de 128 × 128, une préparation contient 128 Kio de doubles. Avec 32 lignes et 16 colonnes modifiées, la 0.58 gardait les deux préparations entre deux appels. La 0.59 en conserve une et utilise une zone temporaire de 64 Kio pour les groupes de lignes de A. Ce choix économise **128 Kio de stockage persistant** dans ce cas. Il peut demander davantage de conversions de A que le chemin à deux préparations. Les petits changements continuent donc de bénéficier des deux côtés préparés.

Le [cache](../core/src/cache.rs) compte désormais la capacité des entrées au lieu de leur seule longueur logique. Il additionne ces deux capacités et la borne de sortie `max(lignes(A), colonnes(A)) × colonnes(B)` pour le produit matriciel, avec un plafond de 196 608 coefficients. Un ancien tampon tronqué peut dépasser ce plafond. Un nouveau grand produit hors budget évince alors l’ancienne préparation. Le moteur cesse de rechercher les modifications dès la 33ᵉ ligne distincte et libère les anciens panneaux avant d’allouer ceux du recalcul complet. L’éviction concerne les caches internes. Les variables de l’utilisateur restent propriétaires de leurs données.

## FFT de 4 096 points

Une sortie de 4 096 complexes doubles occupe 64 Kio. Pour un signal réel, les échantillons sont regroupés par paires dans les 32 premiers Kio. Les 32 Kio de fin sont libres jusqu’à la construction du spectre conjugué. Le [noyau FFT](../core/src/fourier/kernel.rs) prête cette seconde moitié au plan si sa demande de mémoire temporaire y tient. Rust garantit la séparation des deux tranches par `split_at_mut`. Le moteur écrit ensuite la fréquence de Nyquist et les fréquences conjuguées, en remplaçant toutes les données temporaires.

Les plans allouent à la demande leur espace temporaire propre. S’il faut davantage que la moitié libre, le moteur reprend la voie classique. Un plan déjà utilisé pour une autre opération peut conserver un espace existant. La mesure de mémoire du plan ne comprend ni les coefficients trigonométriques, ni le stockage interne de RustFFT, ni les entrées et sorties. Le chemin de la grande FFT réelle s’applique aux vecteurs pairs admissibles dès 4 096 points.

Le [routage des sorties](../core/src/fourier.rs) s’applique aux deux types de signal, réel et complexe. Après un échec du cache exact, le moteur peut reprendre immédiatement la sortie précédente si elle n’a plus d’autre propriétaire. Si elle reste affectée à une variable, il peut utiliser l’avant-dernière sortie. Le tampon retenu doit être unique, pouvoir contenir toute la nouvelle sortie et avoir une capacité d’au plus 32 768 coefficients. Les changements de longueur dans cette capacité ne demandent pas de réallocation. Chacune des voies réécrit tous les coefficients avant de rendre le résultat. Un ancien spectre utilisé comme entrée ou encore visible ne peut pas servir de tampon de travail.

## Vérification et reproduction

Le 22 décembre 2026, les 29 tests Rust ciblés ont réussi en mode debug Windows GNU x64, avec 51 autres tests exclus par le filtre. Le test `long_product_session_bounds_preparations_and_detaches_only_live_aliases` contrôle les 256 produits successifs d’un carré de 128, chacun comparé bit à bit au calcul complet. Il vérifie la capacité allouée des préparations après chaque appel.

| Appels | Lignes de A / colonnes de B modifiées | Stockage persistant des préparations |
|---|---:|---:|
| 1 à 96 | 32 / 16 | 128 Kio |
| 97 à 128 | 3 / 3 | 256 Kio |
| 129 à 160 | 48 / 16 | 0 Kio |
| 161 à 256 | 32 / 16 | 128 Kio |

Sur les 224 mises à jour incrémentales, 210 réutilisent l’adresse de sortie. Les 14 autres conservent volontairement un alias de l’ancien résultat et obtiennent une nouvelle adresse sans modifier l’alias. Ce contrôle porte sur les tampons du cache. Il exclut les écritures sur les opérandes, les allocations intermédiaires et la mémoire résidente du processus.

Les autres cas couvrent un dernier groupe incomplet de huit lignes, une entrée tronquée dont la capacité dépasse le budget, le retour de 4 096 à 2 048 puis à 4 096 points sans changement d’adresse, et la réutilisation d’un ancien spectre en entrée. Le contrôle de la demi-sortie part de valeurs temporaires NaN et infinies, puis vérifie l’égalité de chaque composante avec la variante à zone de travail dédiée.

Dans le répertoire `core`, exécuter les contrôles suivants.

```sh
cargo test --locked --lib -- cache::tests fourier::
cargo run --locked --release --example fft058 -- 1000 scratch > scratch059.csv
```

Le [banc isolé](../core/examples/fft058.rs) en mode `scratch` compare six longueurs réelles de 512 à 16 384 points. A utilise la zone de travail du plan et B la demi-sortie si elle convient. Deux plans séparés évitent de compter la mémoire demandée par A dans le résultat B. La même entrée variable alimente les deux passages, en alternant AB et BA. Après 50 préchauffages, les colonnes `a_ns` et `b_ns` conservent les temps bruts de chaque paire. Les colonnes `a_scratch_bytes` et `b_scratch_bytes` indiquent la capacité finale en octets des deux tampons temporaires. Chaque paire doit coïncider bit à bit, y compris les préchauffages. Les tailles inférieures à 4 096 servent de témoins expérimentaux. La commande sans `scratch` conserve le comparatif historique.

Ces chronométrages excluent la création des plans et des sorties, les vérifications, la sérialisation des trames, les tubes, Node et le rendu VS Code. Ils n’établissent pas l’origine d’un pic de latence hors du processus Rust. Les mesures de la commande avec lecture systématique ou différée sont à interpréter séparément.
