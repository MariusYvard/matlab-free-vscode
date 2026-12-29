# MATLAB Free 0.65.0

La révision 3 cible les mises à jour d’une ligne sur ARM64 et WebAssembly SIMD, la réutilisation des [plans FFT](fft-065.md) et les rotations de plusieurs surfaces. Les [mesures par plateforme](performances-065.md) séparent les comparaisons avec la 0.64 et la première correction 0.65 du 29 décembre.

La révision 2 étend le réemploi des matrices jusqu’à 65 536 coefficients par tampon. Essayez les [48 fonctions de statistiques et de traitement du signal](toolbox-065.md) ou consultez les [blocs Simulink et Simscape](blocs-065.md). Le moteur Rust exécute localement les signatures indiquées. Il ne charge pas les bibliothèques binaires propriétaires.

## Qualification du 29 décembre 2026

Les [six VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52487360511) correspondent au [moteur f4c1557](https://github.com/MariusYvard/matlab-free-vscode/commit/f4c1557691c5565b500ea0ae25314d216d7064d0). Les trois campagnes couvrent chaque architecture. Face à la 0.64 sous Node 24, le P95 long du produit 384 × 64 × 32 baisse sur les six éditions. Le P95 court reste en hausse sur Linux ARM64. Les FFT alternées bénéficient du cache dans les deux essais Windows. Les pointes de la FFT 4 096 et les rotations doubles ne sont pas stabilisées sur tous les parcours. Consulter les [séries et limites](performances-065.md) avant de généraliser un gain.

## Quatre essais dans VS Code

Dans un espace local de confiance, installer le VSIX de sa plateforme et vérifier la commande d’état du moteur. Le paquet universel contient Rust WebAssembly SIMD. Les éditions Windows x64, Linux x64 et ARM64, macOS Intel et Apple Silicon embarquent aussi leur exécutable. Aucune installation de Python, Rust ou MATLAB n’est requise pour ces essais.

1. Exécuter [probability065.m](../examples/probability065.m), puis modifier la probabilité recherchée pour tester les queues supérieures. Les [domaines numériques](numerique-065.md) indiquent les cas limites.
2. Exécuter [coupes065.m](../examples/coupes065.m). Activer **Synchroniser**, puis **Sondes** et **Coupe**. Les deux vues partagent la position de mesure sur une grille identique. Le [guide graphique](figures-065.md) décrit le CSV et les raccourcis clavier.
3. Ouvrir [joule065.mdl](../examples/joule065.mdl) et comparer les températures de la plaque et des éléments chauffants. Les [deux réseaux](simulation-065.md) partagent une commande, avec des états physiques indépendants.
4. Essayer le [scénario de reprise](objets-065.md) et restaurer l’instantané dans un espace vide. Conserver les classes à côté du projet et protéger le fichier en clair.

### Construire et relire une matrice creuse

```matlab
T = spdiags(1,[-1 0 1],10000,10000);
disp(nnz(T))
[bands,offsets] = spdiags(T);
disp(offsets)
p = pascal(6,2,'single');
disp(class(p))
```

Le tridiagonal comporte 29 998 valeurs non nulles. Les indices vont de −1 à 1. L’éditeur de doubles refuse une mutation de matrice single. Une conversion explicite par `double(p)` permet de préparer une copie pour l’éditeur.

## Périmètre de la livraison

[Calcul](calcul-065.md) · [Architecture](architecture-065.md) · [Signatures](signatures-065.md) · [Couverture](couverture-065.md) · [Comparatif](comparatif-065.md) · [Résultats](performances-065.md) · [Banc interactif](performances-065.html)

L’extension vise un sous-ensemble des langages et bibliothèques MathWorks. Les signatures portées, types, tolérances et formats sont documentés séparément. Les projets qui utilisent des méthodes propriétaires, des objets de toolbox, des blocs non gérés ou des réseaux physiques couplés arbitraires doivent encore être qualifiés. Cette livraison locale n’inclut aucune publication Marketplace.

## Contrôles dans l’éditeur

Les deux VSIX Windows et portable sont installés chacun dans un profil de recette isolé. Un compagnon de test invoque les commandes de l’extension installée. Les deux modes vérifient les probabilités, la persistance des variables entre fichiers, le tridiagonal de 29 998 coefficients et le tracé des deux surfaces. Dans le profil portable, le test ouvre aussi le fichier MDL, règle la durée à 0,05 s et le pas à 0,00005 s, puis actionne **Simuler** et attend l’oscilloscope. La vue annonce deux réseaux indépendants, dix états et 1 001 échantillons par signal. Le contrôle numérique contre Simscape est exécuté séparément sur le SLX. Ces manipulations dans l’hôte VS Code ont été réalisées sous Windows uniquement.

Dans les deux profils scientifiques, le [script des bibliothèques](../test/parity/toolbox065_cases.m) a été exécuté avant les autres fichiers. Un contrôle de forme en fin de script vérifie la dernière sortie et un moment de tableau multidimensionnel. La comparaison numérique détaillée avec MATLAB a lieu dans le [workflow de référence](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52487360541) et sur les moteurs extraits, séparément des gestes dans VS Code.

## Priorités proposées pour la 0.66

1. Distinguer le réveil système du temps passé dans le client sur Linux ARM64, puis vérifier les séries courtes de 384 × 64 × 32 avec la trace du planificateur.
2. Isoler les latences extrêmes des FFT réelles et complexes sur Linux et Apple, en distinguant la taille, les allocations et les événements de la boucle Node.
3. Stabiliser les changements de hauteur et les rotations de deux vues. Vérifier la restitution des sondes avec NVDA et mesurer l’affichage dans VS Code sur macOS et Linux.
4. Comparer les quatre opérateurs PS à des chaînes Simscape exportées, puis aborder les conversions dimensionnées et les contraintes différentielles et algébriques.
5. Étendre les tests Simulink aux signaux vectoriels, bus, transitions multirates, réinitialisations asynchrones et boucles algébriques.
6. Porter de nouvelles signatures utilisées dans les projets scientifiques réels, leurs erreurs et avertissements, les objets de toolbox et les tableaux de classes, avec un cas MATLAB pour chaque comportement revendiqué.
