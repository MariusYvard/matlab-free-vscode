# Prise en main · 0.70.0

Choisir une seule édition depuis la livraison locale. Dans la palette de VS Code, ouvrir **Extensions: Install from VSIX…**, sélectionner le fichier, puis rouvrir VS Code. L’édition sans suffixe utilise WebAssembly SIMD. Le réglage `matlabFree.engine` permet de choisir le moteur dans un paquet natif. Vérifier le moteur réellement actif après le premier calcul et à la fin de la session.

## Explorer les exemples 0.70

1. Ouvrir le dossier [project070](../examples/project070/reflect070.m) et lancer reflect070.m avec ses deux classes voisines. Le vecteur de contrôle attendu est `[1 1 1 0 0 0 1 1 1 1]`.
2. Ouvrir [loop070.mdl](../examples/loop070.mdl). Simuler huit secondes au pas de 0,125 s. Observer les deux sorties du retour saturé avant et après la commutation à une seconde.
3. Ouvrir [joule070.mdl](../examples/joule070.mdl). Simuler 0,05 s au pas de 0,00005 s. Repérer les seize sorties et vérifier les unités de tension et de courant.
4. Lancer [signal070_cases.m](../test/parity/signal070_cases.m) pour explorer les résultats nommés r01 à r26. Les tableaux de trois dimensions, le produit scalaire conjugué et le tri complexe font partie des résultats contrôlés.
5. Exécuter [arrays070.m](../examples/arrays070.m) pour observer la saturation des entiers, le retrait de tendance et la courbe du maximum glissant de l’enveloppe. Les coefficients du dernier système linéaire valent 1 et 2.

## Calibrer une série

Exécuter le fichier [options069.m](../examples/options069.m) entier. L’argument de calibration contient le gain et le décalage. Le second groupe règle le pas d’échantillonnage. Le dernier élément des trois résultats doit valoir 64, −189 et 123. Remplacer `Stride=2` par `Stride=17` pour déclencher le refus du validateur local. Le corps de la fonction ne doit pas produire de résultat.

```matlab
x = reshape(1:24,2,4,3);
s = trapz(x,3);
p = cumtrapz(x,3);
assert(s(1)==18)
assert(p(17)==18)
```

Le [jeu de calculs](../test/parity/signal069_cases.m) contient aussi une grille irrégulière, des données complexes, des pages en simple précision et des lois de probabilité.

## Étudier une rétroaction

| Modèle | Durée | Pas | Observation |
|---|---:|---:|---|
| [Bus projeté](../examples/bus069.mdl) | 8 s | 0,125 s | Deux voies, valeurs initiales partagées puis évolution indépendante |
| [Saturation](../examples/loop069.mdl) | 8 s | 0,125 s | La sortie Y1 passe de −2 à 8/3 à 1 s |
| [Électrothermique](../examples/thermal069.mdl) | 0,05 s | 0,00005 s | Comparer DriveW et TransferMW dans leurs unités. BiasW reste à 0,25 W |

Dans le Scope, sélectionner une voie et placer le seuil dans la plage mesurée. J et K parcourent les franchissements. Maj+J et Maj+K se déplacent par cycle complet. Sur un signal monotone, aucune période n’est déduite d’un seul front. Dans les figures 3D, utiliser L pour lier les vues et R pour relire leur orientation.

## Périmètre

Les fichiers MATLAB, SLX ou MDL importés doivent utiliser des opérations que le moteur sait exécuter. Consulter [la simulation](simulation-069.md), [les contrats](objets-069.md), [la couverture](couverture-069.md) et [l’audit](architecture-069.md). Le laboratoire HTML livré superpose les sorties de modèles précis aux références enregistrées. Il fonctionne hors ligne. Pour exécuter de nouveau le modèle, ouvrir le fichier dans l’extension.
