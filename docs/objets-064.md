# Reprendre une session avec des objets en 0.64

## Essai dans VS Code

Ouvrir le dossier [project062](../examples/project062) comme espace de travail local de confiance. Exécuter cette sélection dans un script du dossier.

```matlab
h = lab062.Counter062(5);
alias = h;
peer = lab062.Counter062(7);
h.Peer = peer;
peer.Peer = h;
old = lab062.Counter062(2);
group = [h peer old];
delete(old);
v = lab062.Sample062(3);
samples = [v v];
samples(2).Value = 4;
```

Enregistrer un instantané de session avec la commande de l’extension. Exécuter `clear` dans le même espace puis restaurer l’instantané. Garder les fichiers de classe du projet accessibles.

```matlab
alias.add(2);
disp([h.Amount peer.Peer.Amount group(1).Amount])
disp(isvalid(group))
disp([v.Value samples.Value])
```

Les trois lignes attendues sont `7 7 7`, `1 1 0` et `3 3 4`. La première vérifie que les trois chemins mènent au même compteur, y compris à travers le cycle. La seconde montre que le dernier élément est toujours invalide. La troisième vérifie les copies indépendantes de la classe valeur.

Exécuter ensuite `alias.add(3); peer.Amount=-1;` en une seule sélection. Le mutateur de [Counter062](../examples/project062/+lab062/@Counter062/Counter062.m) refuse la valeur négative. Une nouvelle lecture de `h.Amount` donne encore 7. Le moteur annule aussi un `delete` suivi d’une erreur ou les mutations d’un essai interrompu pour charger un fichier manquant.

## Ce qui est conservé

Le [format interne](../core/src/checkpoint/objects.rs) `MFVS0003` stocke les variables et une seule définition par instance handle active. Les références contiennent une identité locale, un nom de classe et un indicateur de validité. Le [registre](../core/src/script/references.rs) conserve le dernier identifiant attribué. Après restauration, le prochain constructeur alloue un nouvel identifiant. Les objets supprimés ne revivent pas et les cycles ne provoquent aucune duplication récursive.

Les classes valeur conservent leurs champs et le contrôle d’accès requis. Les tableaux d’objets homogènes conservent leur forme et leur ordre par colonnes. Les références peuvent être imbriquées dans des propriétés, des structures et des cellules. Une session contenant des objets peut aussi contenir des tableaux numériques réels, complexes ou logiques, des tableaux à plusieurs dimensions, des caractères, des chaînes et des valeurs manquantes. Les composantes numériques sont stockées bit à bit.

L’instantané est un fichier local de données. Il ne contient ni code de classe ni corps de fonction. La restauration n’appelle aucun constructeur, mutateur ou destructeur. Les appels ultérieurs aux méthodes et aux accesseurs chargent les définitions du projet. Les modifications de ces fichiers depuis la sauvegarde peuvent donc changer le comportement des objets. Les membres privés sont présents dans le fichier, qui doit être protégé comme les données du projet.

L’export MAT des objets reste indisponible. Les points de reprise purement numériques et les instantanés texte `MFVS0002` conservent leurs formats. Les fonctions anonymes ou nommées et les matrices creuses empêchent l’enregistrement d’un graphe d’objets. Une session hors limites reste soumise aux bornes du journal de reprise.

## Contrôles de lecture

Le [lecteur](../core/src/checkpoint.rs) exige un espace vide. Il construit un candidat isolé et vérifie les données avant de remplacer la session. Il rejette une trame tronquée, des noms ou dimensions invalides, des identités contradictoires, une entrée inaccessible, un alias actif sans instance, une référence supprimée reliée à une instance active ou des octets supplémentaires. La réécriture canonique doit retrouver les mêmes octets. Ce contrôle structurel ne garantit pas la provenance du fichier.

| Limite du format objet | Maximum |
|---|---:|
| Taille totale | 2 Mio |
| Variables à la racine | 128 |
| Instances handle actives | 4 096 |
| Noms de champs par structure ou instance | 256 |
| Éléments par tableau d’objets, cellules, chaînes ou structures | 16 384 |
| Valeurs et éléments de structure comptabilisés | 65 536 |
| Éléments numériques ou logiques cumulés | 65 536 |
| Texte UTF-8, noms compris | 256 Kio |
| Profondeur des valeurs imbriquées | 16 niveaux |

## Classes abstraites

Une classe peut déclarer `classdef (Abstract)`, une propriété dans `properties (Abstract)` ou une signature sans corps dans `methods (Abstract)`. La construction d’une classe abstraite ou d’une sous-classe incomplète échoue. Les méthodes héritées peuvent appeler les implémentations de la sous-classe concrète. Les accesseurs et les valeurs initiales appartiennent à la propriété concrète, qui doit respecter les droits de lecture et d’écriture de la déclaration abstraite. Les règles suivent le sous-ensemble décrit dans la [documentation MathWorks sur les membres abstraits](https://www.mathworks.com/help/matlab/matlab_oop/abstract-classes-and-interfaces.html).

Le [test Rust](../core/tests/objects064.rs) appelle la même méthode héritée sur deux classes concrètes différentes, conserve les deux références dans une cellule et refait un appel après restauration. Les restrictions d’[héritage simple et de tableaux homogènes](objets-063.md) restent applicables.

## Reproduction

Depuis la racine du dépôt, sur un moteur compilé avec cette version et après installation des dépendances de l’extension, lancer les contrôles suivants.

```sh
cargo test --locked --manifest-path core/Cargo.toml --test objects064 --test objects063 --test objects062
cargo test --locked --manifest-path core/Cargo.toml --lib checkpoint::
node extension/test/objects061.cjs extension/out - 064
```

Le [test du worker](../extension/test/objects061.cjs) utilise 1 100 appels distincts à `alias.add(i)`. Le montant initial de 5 atteint 605 555. Le test vérifie la présence d’un instantané objet dans le journal, deux arrêts réels du worker, une restauration explicite, le refus d’une trame tronquée et le maintien des restrictions sur un champ privé. Choisir `MFV_EXPECT=native` pour le worker natif du paquet et `MFV_EXPECT=auto` pour le choix automatique. Sans cette variable, le test cible WebAssembly.
