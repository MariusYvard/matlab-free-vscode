# Produits et FFT · MATLAB Free 0.60.0

## Modifier plusieurs lignes avant un produit

Le [bilan 0.59](performances-059.md) signalait des hausses de P95 pour 32 lignes sous Linux. Sur macOS Intel, le chemin automatique dépassait même le coût d’un produit complet à 24 lignes. La commande chronométrée comprend les affectations de la forme `A(i,j)=v`. Auparavant, [l’interpréteur](../core/src/script.rs) conservait la valeur dans la table des variables et en créait une copie partagée avant chaque écriture. La première mutation de cette copie devait dupliquer tout le tableau.

La 0.60 résout les indices, évalue le membre droit et vérifie les dimensions avant de prendre un accès mutable à la variable numérique 2D. Le membre droit voit ainsi toutes les valeurs antérieures, y compris dans `A([2 1])=A`. Chaque nouvelle transaction conserve son instantané initial. Une affectation détache le tampon uniquement si un autre propriétaire le partage encore. Une instruction qui crée un nouvel alias entre deux mutations peut donc imposer une copie supplémentaire.

Sur une matrice 128 × 128, le tampon dense interne contient 16 384 complexes doubles de 16 octets, soit 256 Kio même lorsque le signal est réel. Voici les copies des coefficients de A induites par des écritures scalaires successives dans une seule transaction, avec un instantané initial et sans nouvel alias.

| Écritures | 0.59 | 0.60 |
|---:|---:|---:|
| 24 | 6 Mio | 256 Kio |
| 32 | 8 Mio | 256 Kio |

Ce calcul exclut les autres variables, le résultat, les allocations temporaires et la mémoire résidente. Les seuils de sélection du [produit](../core/src/matrix/product.rs) restent ceux de la [0.59](calcul-059.md). Chaque ligne retenue est recalculée sur toute sa dimension intérieure.

Pour les tampons de 2 048 à 65 536 coefficients, une [liste bornée](../core/src/matrix/buffer.rs) conserve jusqu’à 64 indices d’écriture de 16 bits, doublons compris, et une référence faible à l’instantané qui a subi le détachement. Cette référence ne conserve pas les anciens coefficients. Le raccourci s’applique seulement si cet instantané précis est encore la clé du [cache](../core/src/cache.rs). Pour une matrice déjà validée réelle et finie, les bandes de huit coefficients touchées sont alors les seules à comparer et à revalider. Les comparaisons portent sur les bits des deux composantes. Une écriture libre sur une tranche mutable, un changement de longueur, un dépassement ou un autre instantané rétablissent le contrôle général. Le cache ne déduit jamais l’égalité de deux matrices de leur seule liste d’indices.

## Spectre réel de 4 096 points

Le [noyau](../core/src/fourier/kernel.rs) réutilise toujours la seconde moitié de la sortie pour la zone de travail RustFFT lorsque celle-ci tient dans l’espace disponible. Dès 4 096 points sur le chemin réel pair, chaque recombinaison écrit immédiatement deux fréquences positives et leurs deux conjuguées. Cette fusion évite une relecture de 2 047 complexes à 4 096 points. Les composantes continue, de Nyquist et du quart du spectre reçoivent leur traitement propre. Les plans plus exigeants conservent le chemin de secours. La FFT complexe garde la lecture directe du vecteur partagé.

Le [banc isolé](../core/examples/fft058.rs) conserve ses deux modes historiques. Le mode `mirror` compare le miroir séparé de la 0.59 et le miroir fusionné de la 0.60, avec le même plan, deux sorties distinctes et une entrée modifiée à chaque paire. Les ordres AB et BA alternent. Chaque fréquence réelle et imaginaire doit coïncider bit à bit, y compris sur les 50 paires de préchauffage par taille. Les longueurs inférieures à 4 096 sont des témoins.

Depuis `core` les trois commandes produisent les séries brutes.

```sh
cargo run --locked --release --example fft058 -- 1000 > fft058.csv
cargo run --locked --release --example fft058 -- 1000 scratch > scratch059.csv
cargo run --locked --release --example fft058 -- 1000 mirror > mirror060.csv
```

Le 22 décembre 2026, trois essais exploratoires sur Windows x64 GNU ont utilisé le même exemple compilé directement avec rustc, optimisation 2 et LTO, en réutilisant la bibliothèque RustFFT de release. Sur 1 000 paires par essai à 4 096 points, les écarts de P95 du miroir fusionné étaient de −2,5 %, −2,6 % et −5,1 % (quantiles inclusifs). Les six tailles de chaque essai ont réussi les comparaisons bit à bit. À 16 384 points, le P95 a varié de −9,3 % à +1,8 %. Le poste exécutait également des travaux de développement. Ces essais excluent le worker, les tubes, le transfert des spectres et l’affichage.

## Inverses 2D et multidimensionnelles

Les options `'symmetric'` et `'nonsymmetric'` de [ifft2](https://www.mathworks.com/help/matlab/ref/ifft2.html) et [ifftn](https://www.mathworks.com/help/matlab/ref/ifftn.html) sont acceptées avec ou sans dimensions explicites. Une chaîne scalaire entre guillemets doubles fonctionne aussi pour `ifft`. Le moteur conserve son traitement habituel en mode `'nonsymmetric'`.

```matlab
volume = reshape(cos(1:60),5,4,3);
pages = ifft2(fft2(volume),5,4,'symmetric');
restored = ifftn(fftn(volume),'symmetric');
```

En mode symétrique, le [moteur](../core/src/fourier.rs) ajuste les tailles demandées puis reconstitue les couples de fréquences opposées sur tous les axes transformés à la fois. Pour `ifft2`, chaque page est indépendante. Pour `ifftn`, les indices de pages participent aussi à la symétrie. Les coordonnées qui coïncident avec leur opposé ont une partie imaginaire nulle. Le résultat est réel.

L’option vise un spectre conjugué symétrique aux erreurs d’arrondi près. Pour un spectre incohérent, le moteur privilégie la fréquence positive du premier axe non confondu avec son opposé dans l’ordre MATLAB. La concordance avec MATLAB sur des entrées arbitrairement asymétriques reste hors de la comparaison. Les dimensions doivent toujours être positives et respecter la limite existante d’un million de coefficients.

## Contrôles

Depuis la racine du dépôt, avec une CLI locale en mode debug indiquée par `MFV_CLI`, lancer les tests ciblés et la comparaison NumPy.

```sh
cargo test --locked --manifest-path core/Cargo.toml --lib -- cache::tests fourier:: matrix::
python test/parity/fft060.py --numpy
```

Depuis MATLAB dans `test/parity`, lancer `fft060` pour produire `fft060.mat`. Ensuite, depuis la racine du dépôt, `python test/parity/fft060.py` vérifie les références MATLAB contre NumPy puis le moteur contre MATLAB. La variable `MFV_VSIX` sélectionne un paquet local à la place de la CLI. Le contrôle utilise le [même script](../test/parity/fft060_cases.m) pour les deux moteurs, vérifie les dimensions, le caractère réel ou complexe et la finitude des valeurs. Les tolérances absolue et relative sont respectivement de `2e-12` et `2e-11`.

Le 22 décembre 2026, la CLI Windows GNU x64 en mode debug a réussi la comparaison avec NumPy 2.5.5 et SciPy 1.18.1 sur 9 tableaux et 406 valeurs. L’écart absolu maximal était de `3,97205 × 10⁻¹⁵`. Cette mesure locale exclut MATLAB et les VSIX. Les essais Rust couvrent notamment les écritures dispersées sur 24 et 32 lignes, la restauration après une erreur survenue après le produit, les alias du membre droit, les zéros signés et la symétrie conjointe de spectres à trois axes.
