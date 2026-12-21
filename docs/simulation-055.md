# Simulation et automatique en 0.55.0

## Changer l’horizon sans conserver une trajectoire

Le [lecteur des demandes binaires](../core/src/simulation/frames.rs) distingue une répétition exacte et un changement de durée. Une trame disponible est copiée si tous les octets de la demande sont identiques. Pour une nouvelle durée, une partie des réseaux continus peut réutiliser sa topologie compilée, ses opérateurs et ses conditions initiales. L’intégrateur redémarre au temps zéro et recalcule chaque intervalle, y compris un dernier intervalle fractionnaire.

- La demande initiale doit être valide et tenir dans 64 Kio. Le modèle sérialisé doit ensuite rester identique, octet pour octet. Les trois derniers paramètres numériques sont analysés ensemble. Le pas et l’entrée doivent garder les mêmes bits. Une fin de requête de plus de 127 octets impose une analyse complète.
- Le cache conserve au plus un modèle et une trame de 256 Kio au plus par session. Les plafonds portent sur la taille sérialisée. La représentation compilée occupe aussi de la mémoire, avec les limites habituelles de 256 blocs et 1 024 connexions.
- Après un changement de durée sur ce chemin, la réponse est rendue sans la recopier pour le cache. Une seconde demande identique rétablit la trame en cache. Les modèles physiques, hiérarchiques développés, à routage virtuel, à états échantillonnés et à solveur raide sont exclus de la réutilisation de la topologie. La limite de 20 000 pas reste applicable.

La [construction des blocs](../core/src/simulation/blocks.rs) et le [pilotage de la simulation](../core/src/simulation/driver.rs) sont séparés du graphe. Le [noyau RK4](../core/src/simulation/rk4.rs) possède un chemin pour deux états avec tableaux fixes et ordre arithmétique conservé.

## Bouclage discret et bilan physique

Le [script de démonstration](../examples/feedback055.m) ferme deux systèmes à deux entrées et deux sorties, de période 0,125 s. Le contrôleur additionne le quart de la sortie courante à la sortie précédente. Avec un état initial nul, les lignes de Y055 attendues sont (0, 0), (1, 2), (3,25, 4) et (4,8125, 4). Le [calcul discret](../core/src/control/mimo.rs) réutilise les matrices temporaires sur toute la grille et calcule les sorties avant le changement d’état. Les limites de période commune et de 16 états cumulés restent en vigueur.

Les [tests scientifiques](../core/tests/simulation055.rs) vérifient également un état initial non nul, une transmission directe et le refus d’un échantillonnage irrégulier. Un contrôle thermique indépendant modifie en mémoire une copie de [joule_boitier.mdl](../examples/joule_boitier.mdl). Deux corps de 2 et 3 J/K partent de 307 et 292 K. La puissance fournie est de 20 W. Les deux pertes vers l’ambiance à 300 K sont évaluées à partir des températures. Le test compare leur bilan intégré par trapèzes à la variation de l’énergie stockée, sur 1 001 échantillons, en mode fixe et adaptatif. Le flux entre les deux corps s’annule dans ce bilan global. Cette vérification couvre le réseau donné et ne généralise pas la résolution physique.

Depuis le répertoire core, lancer `cargo test --lib simulation::frames` puis `cargo test --test simulation055`.
