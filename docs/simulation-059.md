# Horloges, interruptions et chauffage commandé en 0.59.0

## Échantillonner une consigne sur sa propre horloge

Le [script clocks059.m](../examples/clocks059.m) utilise trois périodes. Le procédé G fonctionne toutes les 30 ms, le contrôleur H toutes les 40 ms et la consigne R toutes les 50 ms. Les sorties restent sur une grille de 10 ms. Cette fonction est propre à MATLAB Free.

```matlab
events = [0.015 -2 0 0; 0.070 2 -2 0; 0.130 0 2 0; 0.275 1 0 1];
[Y,T,X,V,N] = mfv_multirate(G,H,R,t,x0,[0.01 0.02],-1,events,[0.05 0.02]);
```

Le neuvième argument facultatif indique la période et le décalage initial de la consigne en secondes. Ces deux valeurs sont des multiples du pas de sortie, avec un décalage compris entre zéro inclus et la période exclue. Avec cet argument, `[]` désigne un programme sans événement et la quatrième colonne facultative des événements commande l’acquisition. Par défaut, la consigne est lue à chaque point de la grille.

Chaque ligne décrit un instant, puis une action pour G, H et éventuellement R. Les [règles de la 0.58](simulation-058.md) restent valables pour les actions −1, 0 et 1. Deux actions supplémentaires permettent de suspendre et de reprendre une horloge.

| Action | Effet à l’instant demandé |
|---|---|
| −2 | Suspendre avant un éventuel déclenchement simultané. Les sorties et les états sont maintenus. |
| 2 | Réactiver avant le test périodique, sur la phase d’origine. Les déclenchements manqués sont abandonnés. |

Suspendre deux fois, reprendre une horloge active ou forcer un déclenchement pendant la suspension produit une erreur. Les interruptions sont planifiées et peuvent tomber entre deux sorties. Une consigne forcée hors grille lit la ligne de R au point de grille précédent. La valeur acquise reste disponible jusqu’à la lecture suivante et vaut zéro avant la première lecture. À instant égal, l’acquisition précède la résolution des deux transmissions directes.

La cinquième sortie facultative N contient les nombres de déclenchements de G, H et R. La première ligne couvre seulement l’instant zéro. Chaque ligne suivante couvre l’intervalle ouvert à gauche et fermé à droite entre deux sorties. Dans le script complet, `N059(29,:)` vaut `[3 1 1]`. Le procédé est déclenché à 275, 278 et 280 ms. X montre l’état après les événements antérieurs et avant les déclenchements au point de grille courant.

## Couper et moduler le chauffage de deux masses thermiques

Les deux modèles alimentent une résistance de 5 Ω. Le corps chauffé et le boîtier ont chacun une capacité thermique de 1 J/K. Ils commencent à 302 et 298 K. Les trois conductances valent 1 W/K, du corps vers le boîtier et de chaque masse vers l’air à 300 K.

| Diagramme | Commande | Énergie électrique reçue en 1 s |
|---|---|---:|
| [Coupure](../examples/cut059.mdl) | 2 A puis 0 A à 355 ms | 7,1 J |
| [Impulsions](../examples/pulse059.mdl) | 10 V pendant 100 ms toutes les 200 ms à partir de 35 ms | 10 J |

Le [solveur électrothermique](../core/src/electrical/joule.rs) accepte une source commandée en courant ou en tension reliée à un convertisseur Simulink-PS et à un échelon ou un générateur d’impulsions. Il vérifie le câblage et les unités. Les fronts séparent les intervalles d’intégration de TR-BDF2, y compris en mode adaptatif. Le bilan utilise la puissance de gauche pour terminer l’intervalle et celle de droite pour afficher le point courant. Les fronts intermédiaires ne créent aucune ligne supplémentaire dans les sorties.

Le résidu en joules est la variation d’énergie stockée dans les deux masses, augmentée des pertes externes cumulées et diminuée du travail électrique reçu. Le transfert interne apparaît sur une trace distincte et s’annule dans ce bilan. Les pertes externes sont signées. Un boîtier plus froid que l’air peut recevoir de la chaleur.

## Distinguer les intervalles au repos

Pour les graphes de blocs ordinaires, le paramètre JSON facultatif `system.stepCounts = true` ajoute au résultat du moteur `stepCounts.idle` et `stepCounts.active`. Ces compteurs sont testés via l’API Rust, hors interface. Le premier compte les intervalles où le [pilote](../core/src/simulation/driver.rs) a recopié les sorties stationnaires. Le second regroupe les autres intervalles, même si les valeurs observées n’ont pas changé. Leur somme vaut le nombre de points renvoyés moins un. Les essais adaptatifs, les subdivisions aux fronts et l’initialisation sont exclus du décompte. Les réseaux physiques spécialisés ne produisent pas ces compteurs.

Sur [feedback.mdl](../examples/feedback.mdl) au pas de 10 ms, le test obtient 49 intervalles au repos et 51 actifs pour une seconde en RK4 fixe. En arrêtant à 0,5 s, le dernier point traite l’échelon et donne 49 intervalles au repos et un actif.

## Vérifications reproductibles

1. Depuis `core`, exécuter `cargo test --test simulation059 --test simulation058 --test joule_coupling`. Le [test analytique](../core/tests/simulation059.rs) calcule la moyenne m des écarts à 300 K et la demi-différence d des températures. Pour une puissance P constante entre deux fronts, les équations sont `m′ = P/2 − m` et `d′ = P/2 − 3d`. Les exponentielles exactes servent de référence à onze traces sur une seconde, aux pas de sortie de 2 ms, avec une tolérance absolue de 5 × 10⁻⁵ dans l’unité de chaque trace.
2. Depuis la racine, définir `MFV_CLI` ou `MFV_VSIX` et `MFV_EXPECT` comme en [0.57](simulation-057.md). Exécuter `python test/parity/multirate057.py --numpy`. La comparaison locale avec la CLI Windows GNU en mode debug a validé 22 tableaux et 20 011 valeurs. Sur les nouveaux cas, l’écart absolu maximal est de 8,89 × 10⁻¹⁶ au plus sur la boucle, nul sur le journal et inférieur à 2,02 × 10⁻¹² sur les réseaux couplés.
3. Pour la confrontation à MATLAB, exécuter [multirate057.m](../test/parity/multirate057.m) depuis `test/parity` avec Control System Toolbox. Lancer ensuite `python test/parity/multirate057.py` depuis la racine. Le [comparateur](../test/parity/multirate057.py) exige les dimensions prévues et des résultats finis. Ses tolérances absolue et relative valent respectivement 2 × 10⁻¹¹ et 2 × 10⁻¹⁰.

Les références MATLAB et NumPy résolvent le système algébrique complet à cinq inconnues. Pour le chauffage, elles appliquent la fonction de stabilité scalaire de TR-BDF2 aux deux modes thermiques et intègrent les pertes par trapèzes. Ces comparaisons portent sur une même discrétisation. La vérification locale NumPy ne prouve ni l’exécution dans MATLAB ni l’exécution des diagrammes dans Simscape.
