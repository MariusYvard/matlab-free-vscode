# Calcul, mémoire et protocole de mesure 0.65

## Pourquoi un produit partiel pouvait rester coûteux

Une commande comme `A(1,1)=pass; C=A*B;` conserve l’état publié jusqu’au succès. Dans la [0.64](calcul-064.md), la réutilisation d’une allocation recopiait tous ses coefficients, y compris pour un changement sur une ligne. Pour 384 × 64 × 32, cela pouvait déplacer 393 216 octets pour A et 196 608 pour C. Pour 512 × 64 × 32, ces tailles atteignent 524 288 et 262 144 octets. Ces volumes décrivent les copies de réparation et excluent le calcul et la lecture de la réponse.

Le [tampon](../core/src/matrix/buffer.rs) vérifie que la génération retirée est encore l’origine exacte de la trace. Il compare l’identité avant que `Arc::make_mut` ne détache les références faibles. Uniquement dans ce cas, il répare les positions du tampon d’entrée et les lignes du tampon résultat. En régime établi, avec une seule écriture et 32 colonnes de sortie, les copies correspondantes passent à 16 + 512 octets. Trois lignes modifiées sur 128 × 128 donnent 48 + 6 144 octets. Les valeurs sont recopiées avec les deux composantes IEEE 754. Une écriture libre, une colonne modifiée, une génération manquante ou un alias encore vivant empêchent la réutilisation partielle concernée.

Le [calcul matriciel](../core/src/matrix/product.rs) garde la dimension intérieure complète, le noyau SIMD portable et la sélection de bandes natives. La trace d’une ligne de sortie porte un pas de colonne. Elle ne sert jamais de liste d’indices scalaires. La comparaison de générations consécutives, le retour arrière, le changement de nature et les alias sont exercés dans [les tests du cache](../core/src/cache/recycle064.rs). La révision 2 augmente le plafond des trois réserves de 1 à 3 Mio par session. Un tableau de 65 536 coefficients complexes occupe 1 Mio. Au-delà, ou quand la capacité réservée dépasse cette taille, le moteur conserve le chemin de copie classique. Pour 256³ après édition de A(1,1), la réparation des données de A et C en régime établi porte sur 16 et 4 096 octets au lieu de deux copies de 1 Mio. Cela exclut le panneau de calcul, les métadonnées et le transfert du résultat. Le gain de volume copié ne permet pas de déduire le gain de latence.

## Vecteurs et FFT

La même réparation s’applique aux vecteurs FFT modifiés par indice, y compris de longueur impaire, une fois que la session possède les deux générations. Les anciens profils de 1 025 points sous Linux x64 donnaient 0,33 µs pour la copie d’entrée et 6,38 µs pour le plan immuable au P50. Une seule copie ne suffit donc pas à expliquer les pointes de P99. Le chemin pair réel et les choix de plans arm64 et x64 sont conservés. [RustFFT](https://docs.rs/rustfft/latest/rustfft/trait.Fft.html) peut réserver des tailles de mémoire temporaire différentes selon le plan. Les allocations sont comptées dans un profil séparé. Le parallélisme sur de multiples voies reste celui du moteur antérieur. Les vecteurs unitaires testés ne justifient pas un pool supplémentaire.

| Ce que l’on cherche | Mesure utilisée |
|---|---|
| Préparation, copies, moteur et session Rust | [fft064 extended](../core/examples/fft064.rs), 1 200 mesures pour 997 et 1 025 réels et complexes et 4 096 complexes. Comparaison bit à bit avec la sortie de session pour le plan retenu |
| Permutations | Contre-épreuve sur quatre voies non contiguës, distincte du vecteur contigu. Les permutations internes à RustFFT restent incluses dans le noyau |
| Allocations | [fft063](../core/examples/fft063.rs), noyau, session et sortie gardée par un alias |
| Cache et mises à jour | [kernels056](../test/perf/kernels056.cjs), scénarios automatiques, balayage et recalcul intégral. Les trames MFM1 sont comparées en totalité hors chronomètre |
| Calcul et tubes | [profile061](../test/perf/profile061.cjs) et [transport060](../test/perf/transport060.cjs). Un appel direct natif depuis Node inclut le processus, un appel direct WASM reste en mémoire |
| Worker | [tails056](../test/perf/tails056.cjs), 1 000 mesures et 300 passages instrumentés par scénario |
| Affichage | Commande, observation du texte dans le DOM de VS Code et deux rappels de rafraîchissement. Les rappels ne datent pas la présentation physique des pixels |

### Reproduction

```sh
cargo run --locked --release --manifest-path core/Cargo.toml --example fft064 -- 1200 extended
cargo run --locked --release --manifest-path core/Cargo.toml --example fft063 -- 1200
MFV_BALANCED=1 node test/perf/kernels056.cjs native 0.64.0 0.65.0 120
MFV_CRITICAL=1 MFV_BALANCED=1 node test/perf/kernels056.cjs native 0.64.0 0.65.0 2000
```

Le [workflow](../.github/workflows/native-pairs.yml) extrait les paquets des révisions demandées. Chaque campagne conserve les 60 scénarios historiques après cinq échauffements. Le contrôle complémentaire isole huit cas, dont 32³ et 256³, avec 500 échauffements et 2 000 appels mesurés. Les versions alternent dans une même paire et la séquence des scénarios longs est inversée dans la deuxième campagne. Les options de compilation de [V8](https://v8.dev/blog/liftoff) sont des contrôles expérimentaux. Aucune option n’est imposée à l’utilisateur. Le [compteur d’allocations](../core/examples/alloc065.rs) mesure séparément les sessions 32³, 128³, 192³, 256³ et FFT réelle 1 025. Sous Linux, la première 0.65 et cette révision utilisent la même sonde. Le recoupement entre intervalle de calcul et ramasse-miettes ne suffit pas à lui attribuer le ralentissement.

## Diagonales creuses

[spdiags](https://www.mathworks.com/help/matlab/ref/spdiags.html) aligne les éléments sur les colonnes pour les matrices hautes ou carrées et sur les lignes pour les matrices larges. Le [module](../core/src/sparse/diagonals.rs) construit et remplace les bandes par colonnes compressées, lit directement les coefficients demandés et peut retourner les indices des diagonales actives. Les offsets sont entiers. La construction accepte un scalaire, une colonne répliquée ou une colonne par diagonale de hauteur min(m,n). Les diagonales dupliquées à la création, les sorties vides à l’extraction et les colonnes single ne sont pas couvertes. Le budget de génération est d’un million de positions. Un test produit 29 998 coefficients pour un tridiagonal de taille 10 000. [Sept sorties de référence](../test/parity/diagonals065_cases.m) couvrent les deux orientations, les nombres complexes et les indices hors matrice à la lecture.

## Révision 2 · vérification de la correction 256³

Les trois campagnes ([1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52342923872), [2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52343035976), [3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52343055717)) comparent les trames MFM1 complètes après chaque édition. Les pourcentages sont les médianes de trois variations de P95, en appariant les versions sur la même machine.

| Linux | 0.64 → R2, 120 appels | 0.64 → R2, 2 000 appels | Première 0.65 → R2, 2 000 appels | 0.64 → R2 sous Node 26.15.1, 2 000 appels |
|---|---:|---:|---:|---:|
| x64 | −40,7 % | −80,7 % | −80,3 % | −81,6 % |
| ARM64 | −26,5 % | −70,3 % | −70,7 % | −70,6 % |

La sonde Rust montre une réduction de 2 097 304 octets par appel. La différence correspond aux deux tableaux de 1 Mio et à 152 octets supplémentaires dont la sonde ne distingue pas la provenance. Le compteur Linux de défauts mineurs passe de 96 000 à zéro sur chacun des six lots de 500 appels. Cette sonde compte les demandes à l’allocateur global et les défauts de page du processus. Elle ne donne pas une mesure de bande passante ni une preuve que l’intégralité du ralentissement initial provenait du système de mémoire virtuelle.

## Révision 3 · rectangle et FFT

Le [banc direct](../test/perf/kernels056.cjs) reste inchangé. Chaque paire exécute deux commandes, lit séparément les résultats et compare les trames. La première commande d’une paire suit la validation de la paire précédente. La seconde suit la lecture du premier moteur. Leur environnement temporel diffère donc, même si les versions alternent entre les deux rangs. Les mesures conservent les deux rangs.

Le [diagnostic supplémentaire](../test/perf/transport060.cjs) utilise MFV3 sur les deux révisions. La mesure interne commence après réception de la requête et se termine avant l’écriture de la réponse. La durée d’écriture arrive dans la trame suivante. La période entre la fin de l’écriture précédente et la réception du premier octet inclut le client, le transport et l’attente du processus. Elle ne permet pas de mesurer isolément le temps de réveil par le noyau Linux.

Les [résultats détaillés](performances-065.md) séparent la comparaison appariée avec la révision 2, celle avec la version publiée et les chemins de lecture de la [FFT](fft-065.md).
