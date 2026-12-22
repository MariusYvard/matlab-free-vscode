# Simulation en 0.56.0

## Boucle discrète à deux cadences

[Exemple exécutable](../examples/multirate056.m) · [Calcul Rust](../core/src/control/mimo/multirate.rs) · [Tests scientifiques](../core/tests/simulation056.rs)

```matlab
[Y,T,X,V] = mfv_multirate(G,H,R,t,x0);
```

Cette fonction propre à MATLAB Free étend la simulation numérique de systèmes d’état. La commande MATLAB habituelle `feedback` garde son contrat de période commune. Le nouveau calcul ne produit aucun modèle linéaire invariant fictif.

- Le procédé MIMO discret G reçoit la consigne R diminuée du retour V. Le contrôleur discret H reçoit la sortie Y. Les deux systèmes démarrent à zéro seconde. Les matrices doivent être réelles et finies. Il faut au plus 16 états cumulés et 16 entrées et sorties par système.
- Chaque ligne de R correspond à un instant de t. La grille régulière commence à zéro et contient de 2 à 20 001 points. Chaque période doit représenter entre 1 et 10⁹ pas entiers avec une tolérance de 10⁻⁷ pas. La planification utilise les indices entiers.
- Le vecteur initial facultatif x0 contient les états du procédé puis ceux du contrôleur. Par défaut ils valent zéro. Les sorties facultatives T, X et V donnent les temps en colonne, les états enregistrés juste avant le traitement de chaque instant et le retour. Après un déclenchement, X contient donc dès la ligne suivante le nouvel état interne. Y et V restent maintenus jusqu’au prochain déclenchement de leur propre système.
- Aux déclenchements simultanés, une seule factorisation LU de `I + Dg Dh`, réutilisée sur la grille, permet de résoudre `(I + Dg Dh)y = Cg x + Dg(r − Ch z)`. Une boucle singulière est refusée. La méthode ne garantit pas la précision pour les matrices très mal conditionnées.
- Les décalages de phase, les périodes non commensurables, le retour positif et les modèles continus ne sont pas couverts par cette commande.

Dans la démonstration, le procédé échantillonne toutes les 200 ms et le contrôleur toutes les 300 ms sur une grille de 100 ms. Le retour croise les deux canaux. Les deux horloges coïncident à 0, 0,6 et 1,2 s. Les sorties correspondantes attendues sont (0,8 ⋅ −0,2), (7,05 ⋅ −3,75) et (15,18875 ⋅ −12,81125). Le test compare les 13 lignes de Y, V et X à une récurrence scalaire indépendante. Un autre cas compare une période commune à `lsim(feedback(...))` du moteur local.

## Réseau électrique contraint

[Diagramme MDL](../examples/parallel056.mdl) · [Analyse nodale](../core/src/electrical.rs)

Deux condensateurs sans résistance série entre les mêmes nœuds imposent une seule tension. Le solveur regroupe leurs capacités et conductances de fuite. La tension initiale doit être identique une fois prise en compte la polarité. La topologie source reste inchangée. La réduction exclut les condensateurs à résistance série positive et ne traite pas les contraintes générales de réseaux singuliers.

Le modèle associe 0,125 F et 0,375 F de polarités opposées avec tensions initiales de +1 V et −1 V. Une source de 4 V tombe à zéro à 375 ms. La résistance série externe vaut 2 Ω et la fuite totale 0,5 S. La loi des nœuds donne `dV/dt = U − 2 V` en unités SI.

| Intervalle | Tension analytique en V |
|---|---|
| 0 à 0,375 s | 2 − exp(−2t) |
| Après 0,375 s | (2 − exp(−0,75)) exp(−2(t − 0,375)) |

Sur une seconde, le test fixe utilise des pas de 25 et 12,5 ms. Il contrôle la décroissance de l’erreur et le bilan de l’énergie stockée `V² / 4`. La puissance nette vaut `UI − 2I² − V²/2` avec `I = (U − V)/2`. La perte numérique d’Euler implicite vaut `(ΔV)² / 4` par pas. Le mode adaptatif utilise une grille de sortie à 50 ms pour placer la commutation entre deux sorties. Le cas de polarité incohérente doit échouer.

## Navigation dans le diagramme

Dans un MDL modifiable, sélectionner un bloc puis suivre un lien de la rubrique **Connexions**. Les boutons affichent les deux numéros de port et le nom du voisin. Chaque branche sortante est accessible. Les entrées non reliées sont signalées. La navigation déplace la sélection et le focus dans le niveau courant et conserve l’historique d’édition.

Depuis `core`, exécuter `cargo test --test simulation055 --test simulation056`. Depuis `extension`, après compilation et avec les dépendances de recette disponibles, lancer `node test/studio.cjs`. La recette Playwright utilise un adaptateur de document. Les nouveaux scénarios scientifiques reposent sur des références analytiques locales. Aucune parité externe Simulink ou Simscape n’est déduite de ces tests. Le [cache de topologie continue](simulation-055.md) garde ses limites antérieures.
