# MATLAB Free 0.65.0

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
