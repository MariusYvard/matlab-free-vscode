# Tableaux d’objets et références partagées en 0.62

## Essai dans VS Code

Ouvrir [project062](../examples/project062) comme dossier de confiance et exécuter [main062.m](../examples/project062/main062.m). Le script affiche trois lignes.

```text
3    7    5    11
3   13    5     3
15  15   15    22   15
```

Les deux premières lignes comparent un tableau de [mesures](../examples/project062/+lab062/@Sample062/Sample062.m) et sa copie. La modification de la case `(2,1)` dans la copie laisse intacte la première mesure de la deuxième ligne du tableau d’origine. La lecture `[samples.Value]` suit les colonnes, comme dans la [documentation MATLAB sur les propriétés des tableaux d’objets](https://www.mathworks.com/help/matlab/matlab_oop/accessing_properties_and_methods_in_object_arrays.html).

La troisième ligne provient de deux instances de [Counter062](../examples/project062/+lab062/@Counter062/Counter062.m). La méthode `alias.add(4)` puis `counter.increment()` font passer le même compteur de 10 à 15. Le second compteur atteint 22 via `alias.Peer.Amount`. MATLAB décrit cette [différence entre classe valeur et classe handle](https://www.mathworks.com/help/matlab/matlab_oop/comparing-handle-and-value-classes.html).

Exécuter séparément les sélections suivantes pour observer l’état de la session.

```matlab
h = lab062.Counter062(5);
alias = h;
pair = [h lab062.Counter062(1)];
pair(1).add(3);
disp([alias.Amount pair.Amount])
```

Le résultat est `8 8 1`. Le mutateur de la propriété `Amount` vérifie la valeur avant de modifier le champ privé. Cette deuxième sélection échoue à la deuxième ligne.

```matlab
alias.add(4);
h.Amount = -1;
```

La session MATLAB Free annule toute la sélection. Cette garantie est propre au moteur. Une lecture de `h.Amount` donne encore 8. La sélection suivante affiche `0 0 1`. Le premier élément du tableau conserve une référence invalide et le second reste utilisable, conformément au [contrat de isvalid](https://www.mathworks.com/help/matlab/ref/handle.isvalid.html).

```matlab
delete(alias);
disp([isvalid(h) isvalid(pair)])
clear h alias pair
```

## Périmètre

- Les [tableaux d’objets](https://www.mathworks.com/help/matlab/matlab_oop/creating-object-arrays.html) homogènes non vides acceptent deux dimensions et jusqu’à 16 384 éléments. Les crochets concatènent les objets. Les sélections acceptent les indices linéaires, les couples ligne et colonne, les masques logiques, `:` et `end`. Une affectation remplace des éléments par des objets de même classe ou réplique un scalaire. Un vecteur peut grandir d’un élément par `v(end+1)=obj`. Les formes prises en charge pour les dimensions explicites sont `repmat(obj,m,n)` et `reshape(obj,m,n)` avec des entiers strictement positifs.
- Une méthode appelée sur un tableau reçoit le tableau entier. `[t.Prop]` concatène les valeurs de propriété et `[a,b]=t.Prop` extrait les premières sorties. L’écriture d’une propriété exige un objet scalaire. Les listes de propriétés ne sont pas développées automatiquement dans tous les appels de fonctions.
- Les attributs et règles d’accès des [classes de la version 0.61](objets-061.md) restent applicables. Une classe peut hériter directement de `handle` ou d’une classe qui en hérite. Le [mutateur d’un handle](https://www.mathworks.com/help/matlab/matlab_oop/property-access-methods.html) modifie l’instance sans sortie. Celui d’une classe valeur renvoie l’objet modifié. Chaque constructeur doit préserver l’identité de l’instance en cours.
- `==`, `~=`, `eq`, `ne` et `isequal` comparent les identités de références. Les comparaisons élément par élément acceptent les formes identiques ou un scalaire. `delete(h)` et `h.delete()` invalident les références dans la session. Cette commande intégrée ne supprime aucun fichier.
- Les tableaux hétérogènes, les tableaux vides, les insertions avec des trous, la suppression d’une ligne par `[]`, les destructeurs personnalisés, les surcharges de `eq`, `ne` ou `isvalid` sur les handles, les événements, les écouteurs, les surcharges d’indexation et l’export MAT des objets restent hors périmètre. Le script d’exemple libère ses variables objet avant l’export des six tableaux numériques et logiques.

## Erreurs et reprise

Le [registre de session](../core/src/script/references.rs) limite à 4 096 le nombre d’instances handle simultanément enregistrées. Les références utilisent des identifiants locaux. Les données d’une instance sont copiées à sa première écriture dans une sélection. Le moteur valide ensemble les variables et le registre après succès, y compris pour un lot de scripts. La demande d’un fichier de classe ou d’une fonction supplémentaire abandonne les mutations de l’essai incomplet.

Après validation, le registre conserve les références accessibles depuis les variables, cellules, structures, tableaux, propriétés et captures de fonctions anonymes. Le parcours des identifiants visite une seule fois les cycles. Les données des objets et les variables partagent le budget de deux millions d’unités internes. Ce budget mesure la taille logique des valeurs et ne correspond pas à un nombre d’octets.

Le [journal de la session interactive](../extension/src/RustSession.ts) peut rejouer les commandes validées avec leurs sources après un arrêt du worker. Un objet empêche la conversion du journal en point de reprise numérique. Le journal reste limité à 512 opérations et 16 Mio. Il reste en mémoire pendant la session. Il ne garantit aucune restauration après fermeture de VS Code.

## Vérification

Depuis la racine du dépôt, avec `MFV_CLI` défini si le binaire n’est pas à son emplacement par défaut, le dernier contrôle utilise les valeurs calculées à la main.

```sh
cargo test --locked --manifest-path core/Cargo.toml --test objects062 --test objects061 --test projects
cargo test --locked --manifest-path core/Cargo.toml --lib cycles_are_reclaimed_and_ids_are_not_reused
python test/parity/objects062.py --local
```

Pour la comparaison réelle, exécuter [objects062](../test/parity/objects062.m) depuis `test/parity` avec MATLAB, puis `python test/parity/objects062.py` depuis la racine. Le comparateur vérifie les formes et les 28 valeurs des six variables du fichier MAT. Avec `MFV_VSIX` pointant vers le paquet, le [test du worker](../extension/test/objects061.cjs) résout aussi les deux classes du projet et tue deux fois le worker pour vérifier la reprise après une mutation et après une suppression.
