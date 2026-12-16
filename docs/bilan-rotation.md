# Lire le bilan d’énergie d’un arbre en rotation

Dans MATLAB Free 0.35, ouvrir [bilan_rotation.mdl](../examples/bilan_rotation.mdl), puis lancer la simulation sur 4 s au pas de 0,002 s avec TR-BDF2. L’arbre démarre au repos. À 35 ms, la source applique un couple constant de 4 N·m. La vitesse augmente, le ressort se tend et l’amortisseur dissipe une partie de l’énergie. À long terme, l’angle tend vers 2 rad, le travail reçu vers 8 J, l’énergie du ressort vers 4 J et la dissipation vers 4 J. Le système oscille encore légèrement à 4 s.

Pour activer ce contrôle dans un autre [réseau de rotation](rotation.md), ajouter `EnergyBalance "on"` sur un bloc `Mechanical Rotational Reference` du modèle local. Omettre le paramètre ou utiliser `"off"` pour conserver les seules mesures habituelles. Cette option est propre à MATLAB Free. L’activation concerne l’ensemble du réseau simulé, y compris si plusieurs références sont présentes.

## Les cinq traces supplémentaires

Elles suivent les mesures des capteurs et occupent cinq des seize traces disponibles dans l’oscilloscope. La vitesse en rad/s et les énergies en joules ont des unités différentes. Masquer les autres courbes pour lire les petites variations du résidu.

| Trace en joules | Calcul sur le réseau |
|---|---|
| Énergie cinétique | Somme des termes ½ J ω² des inerties, avec J en kg·m² |
| Énergie élastique | Somme des termes ½ k θ² des ressorts, précharge comprise |
| Dissipation cumulée | Intégrale des puissances D (ωᵣ − ω꜀)² des amortisseurs |
| Travail reçu | Intégrale des puissances τ (ωᵣ − ω꜀) des sources de couple, négative pour une source qui absorbe de l’énergie |
| Résidu énergétique | Variation d’énergie cinétique et élastique depuis le départ, plus la dissipation, moins le travail reçu |

Le [calcul Rust](../core/src/electrical/energy.rs) évalue les puissances sur la grille de sortie et aux deux limites des échelons, même quand ils tombent entre deux échantillons. Il les intègre par trapèzes sans compter les essais du solveur adaptatif. Le travail reçu est calculé à partir du couple et de la vitesse relative. Le moteur ne force pas le résidu à zéro.

## Contrôle analytique et limites

Dans le modèle fourni, pour `u = max(t − 0,035 s, 0)`, les solutions de référence sont

$$
\omega = 4 e^{-u}\sin(u), \qquad
\theta = 2\left[1-e^{-u}\bigl(\cos(u)+\sin(u)\bigr)\right].
$$

Le travail de référence vaut 4θ. Les [tests Rust](../core/tests/rotation_energy.rs) contrôlent la vitesse et les cinq traces à 2 001 instants avec une tolérance absolue de 0,00002 dans l’unité de chaque trace. Un second montage sur une inertie libre vérifie le signe du travail de freinage et les échelons entre deux pas, sur la grille et à l’instant final. Exécuter `cargo test --locked --manifest-path core/Cargo.toml --test rotation_energy`.

Le résidu combine l’erreur d’intégration de la dynamique et celle de la quadrature des puissances. Réduire le pas et comparer les résultats si le résidu est important par rapport aux énergies en jeu. La quadrature n’exploite pas les sous-pas internes adaptatifs. Le bilan ne mesure ni pertes thermiques détaillées, ni échanges électromécaniques, ni rendement d’un entraînement complet. Les contrôles utilisent des solutions analytiques de modèles linéaires locaux, sans comparaison à un export Simscape.
