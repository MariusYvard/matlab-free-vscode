# Performances de MATLAB Free 0.20.0

Essais du 15 décembre 2026 sur le [code du banc](https://github.com/MariusYvard/matlab-free-vscode/tree/027607d86e8255fb5ceea9a5ad81c77a31a8df70/test/perf). Les durées sont exprimées en millisecondes, sous la forme **médiane / 95ᵉ percentile**. Une valeur plus basse indique un délai plus court.

## Comparaison sur la même machine

Le [même serveur GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49512293675) a exécuté MATLAB R2025b, le binaire Rust optimisé et le worker extrait du VSIX sous Linux sur Intel(R) Xeon(R) 6975P-C. Chaque scénario comprend 5 passages de chauffe puis 31 mesures par moteur. Les trois moteurs ont produit des résultats conformes sur les six cas, soit 43 202 valeurs vérifiées par rapport à MATLAB sur la dernière exécution de chaque scénario.

| Scénario | MATLAB | Rust natif | VSIX |
|---|---:|---:|---:|
| Produit de matrices 128 × 128 | 0,345 / 0,368 | 8,099 / 8,179 | 4,473 / 4,548 |
| FFT de 8 192 points | 0,186 / 0,197 | 1,152 / 1,175 | 1,210 / 1,486 |
| Filtre sur 16 384 points | 0,374 / 0,396 | 1,754 / 1,837 | 1,797 / 2,814 |
| Valeurs singulières 40 × 40 | 0,112 / 0,150 | 0,281 / 0,291 | 0,631 / 0,771 |
| Échelon de 2 001 points | 1,516 / 1,616 | 0,175 / 0,191 | 0,513 / 0,892 |
| Simulink · 201 points | 43,511 / 47,237 | 0,034 / 0,034 | 0,252 / 0,748 |

### Où se situe l’écart ?

Sur cet essai, le script de produit matriciel prend environ 13 fois le temps de MATLAB dans le VSIX. Le script de FFT prend environ 6,5 fois son temps. Le calcul de réponse à un échelon est environ 3 fois plus rapide dans le VSIX. Ces chiffres incluent la construction des données et ne suffisent pas à attribuer l’écart à une bibliothèque ou à une opération isolée. Sur Windows, un essai complémentaire du VSIX donne 5,45 ms de médiane pour `answer=A*B;` avec les deux matrices déjà chargées, 1,52 ms pour leur construction seule et 6,49 ms pour le script entier. Les trois séries indépendantes incluent chacune une requête au worker. Elles ne s’additionnent pas directement.

## Sur Windows

Essai local sur Intel Core Ultra 7 258V, huit cœurs, Node 24.22.2. Les sorties WebAssembly ont été contrôlées par rapport au binaire Rust, puis les deux séries ont été comparées aux 43 202 valeurs MATLAB du serveur Linux. L’écart absolu maximal du VSIX est inférieur à 1,86 × 10⁻¹² sur cette série. Les mesures Windows et Linux correspondent à deux configurations matérielles distinctes.

| Scénario | Rust natif | VSIX |
|---|---:|---:|
| Produit de matrices 128 × 128 | 6,204 / 8,770 | 6,533 / 9,661 |
| FFT de 8 192 points | 2,253 / 3,465 | 1,893 / 2,981 |
| Filtre sur 16 384 points | 2,335 / 2,827 | 1,861 / 2,397 |
| Valeurs singulières 40 × 40 | 0,409 / 0,614 | 0,670 / 1,034 |
| Échelon de 2 001 points | 0,335 / 0,567 | 0,531 / 0,803 |
| Simulink · 201 points | 0,038 / 0,052 | 0,419 / 0,920 |

Le chargement d’un nouveau worker dans un processus Node déjà lancé, suivi du calcul de `a=1+1;`, prend 43,202 / 68,303 ms sur 11 essais. La même opération dans un worker déjà actif prend 0,052 / 0,149 ms sur 31 essais. La compilation WebAssembly peut profiter du cache de Node. Le démarrage de VS Code, l’activation de l’extension et le rendu des figures sont hors mesure.

### Volume des résultats de simulation

Le modèle `mfv_decay.slx` est chargé une fois. On garde le pas de 10 ms et on augmente la durée. La dernière courbe de chaque série est vérifiée contre `1,5 × (1 − exp(−2t))`. L’écart absolu maximal reste inférieur à 7,49 × 10⁻¹⁰.

| Échantillons | Médiane / p95 en ms | Taille JSON en octets |
|---:|---:|---:|
| 201 | 0,445 / 0,834 | 5269 |
| 2001 | 1,204 / 1,976 | 52112 |
| 10001 | 5,366 / 6,807 | 264699 |
| 20001 | 10,609 / 13,426 | 539690 |

## Interpréter les mesures

- Les scripts construisent leurs données dans la partie chronométrée. MATLAB évalue leur texte en mémoire. Rust inclut l’interprétation du script et le résumé de l’espace de travail. Le VSIX inclut aussi le passage de messages entre Node et le worker, ainsi que l’encodage et le décodage des résultats.
- Le SLX est lu avant chronométrage. Simulink exécute `sim` en mode normal à chaque passage, avec préparation du modèle et journalisation. Rust exécute le sous-ensemble de blocs qu’il prend en charge. Ces durées mesurent deux parcours utilisateur différents. Elles ne comparent pas isolément les intégrateurs.
- Le temps d’installation, les compilations, les écritures MAT de contrôle et le rendu graphique sont exclus. Le p95 sur 31 valeurs est une estimation sensible à la charge de la machine. Une seule session par plateforme ne suffit pas pour garantir un délai.
- Le banc compare les dimensions, les valeurs finies et une tolérance élémentaire absolue de 2 × 10⁻⁹ complétée par 2 × 10⁻⁷ fois la valeur absolue de référence. Les tests de performance et les [36 comparaisons de référence](rust.md#comparer-les-résultats-à-matlab) sont deux séries distinctes.

## Reproduire

Dans GitHub Actions, lancer **MATLAB and Simulink reference** sur `main`. Le workflow publie les durées brutes dans `test/perf/timings.json` avec les résultats MATLAB. Le banc fonctionne aussi localement avec le SLX issu de ce workflow, un VSIX de confiance décompressé, Node, Rust, Python, NumPy et SciPy.

```sh
mkdir -p results
cargo build --release --example timings --locked --manifest-path core/Cargo.toml
core/target/release/examples/timings results reference/test/parity/mfv_decay.slx
node test/perf/worker.cjs unpacked/extension/out/worker.js results reference/test/parity/mfv_decay.slx
python test/perf/report.py results
```

Le test local utilise Rust comme référence si `results` ne contient pas les sorties et les durées MATLAB. Utilisez un répertoire neuf pour éviter de mélanger plusieurs campagnes.
