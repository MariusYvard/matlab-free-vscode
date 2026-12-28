# Instantanés, identités et reprise en 0.65

La commande d’instantané sauvegarde les données sans exécuter de code à la lecture. Le fichier est local et en clair. Conserver les fichiers de classe du projet pour les appels de méthodes ultérieurs. Le format ne sauvegarde ni les opérations en cours, ni les graphiques, ni le code des classes.

## Essai à reproduire

Dans [project062](../examples/project062), exécuter cette section, sauvegarder la session, faire `clear` puis restaurer.

```matlab
h=lab062.Counter062(5);
peer=lab062.Counter062(7);
h.Peer=peer;
peer.Peer=h;
sp=sparse([1 8],[1 2],[3+4i -2],8,3);
mask=sparse(logical([0 1;1 0]));
mix={h sp mask single(1.25)};
```

```matlab
h.add(2);
disp(peer.Peer.Amount)
disp(full(mix{2}))
disp(class(mix{4}))
```

Le retour au premier compteur donne 7. Le tableau 8 × 3 présente deux coefficients non nuls. Le dernier élément de la cellule est de classe single. La restauration conserve les identités des handles. Les classes valeur gardent leur sémantique de copie indépendante.

## Choix du format

| Contenu | Format de reprise |
|---|---|
| Tableaux numériques admissibles en double ou logiques | MAT canonique après relecture sans perte |
| Texte et tableaux admissibles au format mixte | MFVS0002 |
| Graphe objet dans le sous-ensemble de la 0.64 | MFVS0003 |
| Matrice creuse, simple précision, plan imaginaire explicite à zéros dans un graphe, ligne vide prise en charge | MFVS0004 |

La [sérialisation](../core/src/checkpoint/objects.rs) écrit les fins de colonnes CSC, puis les lignes et les valeurs. Le lecteur impose des bornes croissantes au sens large, un nombre exact de coefficients et des indices de ligne strictement croissants dans chaque colonne. Il rejette zéros explicites et références invalides. Une valeur logique non nulle vaut nécessairement vrai. Les composantes single sont stockées en 32 bits après vérification de leur représentation. Les entiers et mots flottants sont en petit-boutiste. Les plafonds de la [0.64](objets-064.md) demeurent, dont 2 Mio et 65 536 coefficients, pointeurs de colonnes compris pour les données creuses. Une allocation dense de la taille logique d'une matrice creuse n'est pas requise.

Le [lecteur](../core/src/checkpoint.rs) construit une session candidate, contrôle les alias, vérifie la réécriture canonique octet par octet et installe le résultat uniquement dans une session vide. Un fichier tronqué, une colonne incohérente ou un changement artificiel de version sont refusés. Les anciens lecteurs ne savent pas décoder MFVS0004. Aucune conversion automatique de classe MathWorks ou d’objet arbitraire depuis un MAT.

Le [test de projet](../extension/test/objects061.cjs) utilise 1 100 appels distincts, deux interruptions du worker et une restauration explicite. Il contrôle les alias, le cycle, les objets supprimés, une exception après mutation et les restrictions d'accès. Les modes 064 et 065 séparent le contrôle historique du cas mixte. Les classes abstraites, l’héritage simple, les tableaux homogènes et le polymorphisme déjà couverts en 0.64 gardent leurs limites. L’héritage multiple et les tableaux hétérogènes restent à développer.

## Égalité et comparaison après reprise

La comparaison d’identité des références reste prioritaire pour deux objets handle. La nouvelle forme numérique de `isequal(A,B,...)` vérifie les dimensions sans expansion scalaire, puis les coefficients réels ou complexes. Une composante NaN rend la comparaison fausse, y compris si les deux variables partagent le même tampon. Deux matrices creuses sont comparées directement par leurs colonnes canoniques. Les cellules et structures imbriquées ne disposent pas encore d’une égalité récursive générale. Le [test de reprise](../extension/test/objects061.cjs) lit explicitement la matrice complexe depuis une cellule après restauration.
