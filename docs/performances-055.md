# Performances 0.55.0 · Comparaisons avec la 0.54.0

[Rapport interactif hors connexion](performances-055.html) · [Données JSON](benchmark-055.json) · [Référence MATLAB](performances.md) · [Bilan produit](version-055.md)

Télécharger le HTML et l’ouvrir dans un navigateur récent pour filtrer les mesures par cible, quantile et campagne. La page embarque les données. Le bouton CSV exporte la sélection et le bouton JSON l’intégralité du jeu de données.

## Lecture des résultats

Les tableaux d’écarts donnent **médiane / P95**. Une variation négative correspond à une exécution plus rapide. Pour chaque campagne et quantile, l’écart vaut 100 × (temps 0.55 / temps 0.54 − 1). La médiane de ces trois variations conserve les paires de mesures faites sur un même hôte. Elle peut différer du ratio des temps agrégés. Les résultats intègrent tous les changements de la version et ne mesurent pas la contribution isolée de chaque modification.

- Sur les 15 paires exécutées sur les cinq cibles natives GitHub, la variation médiane des durées médianes est de **-26,8 % (15/15 en baisse)** pour trois colonnes modifiées dans le facteur de droite, **-6,2 % (14/15 en baisse)** pour une ligne, **-1,5 % (13/15 en baisse)** pour la FFT complexe 997. Les trois bandes restent en retrait avec **1,0 % (4/15 en baisse)**. Chacune des 15 paires a le même poids.
- En WebAssembly direct hébergé, la simulation à durée variable gagne 42,7 % en médiane et 43,1 % au P95. À durée fixe, médiane −0,6 % et P95 +18,7 %. Le produit fixe 128 × 128 varie de −0,3 % et −2,5 %. Le gain à durée variable est également de 42,7 % en médiane sur le poste local, où le produit fixe varie de +2,4 % et +12,0 %.
- Avec le worker Windows hébergé, 16 des 21 médianes à chaud diminuent en portable, 13 en natif. Au P95, les compteurs passent à 10 et 11. La simulation à durée variable progresse dans les deux modes. Sur la FFT 997, le gain portable observé en direct disparaît avec le worker. Plusieurs P95 restent défavorables, notamment en portable sur le produit 256 × 256, la puissance et la SVD fixe.

## Exécution directe

Le banc natif inclut l’aller-retour par tubes entre Python et le binaire Rust extrait du VSIX. Le banc portable appelle Core dans Node sur Windows, avec le module WebAssembly SIMD extrait du VSIX. Aucune des deux mesures ne comprend le worker TypeScript. Les durées absolues de ces chemins ne sont donc pas directement comparables. Les lignes « Poste local » sont indépendantes des séries GitHub.

| Moteur | Trois bandes | Trois colonnes à droite | Une ligne | FFT 997 | SVD variable | Solveur |
|---|---:|---:|---:|---:|---:|---:|
| Windows x64 | +4.9 % / +12.8 % | -26.8 % / -13.5 % | -2.9 % / -5.1 % | -2.2 % / -1.2 % | +1.0 % / +1.6 % | +0.2 % / -1.9 % |
| Linux x64 | +2.8 % / -1.0 % | -20.6 % / -18.2 % | -2.1 % / -3.2 % | -2.5 % / -2.0 % | -1.5 % / -1.8 % | -0.6 % / +1.6 % |
| Linux ARM64 | +0.3 % / -6.4 % | -35.7 % / -31.7 % | -7.9 % / -12.0 % | -0.6 % / -2.2 % | -0.5 % / -0.8 % | +1.3 % / +0.2 % |
| macOS Intel | +1.0 % / +1.7 % | -8.9 % / -0.2 % | -4.3 % / +6.3 % | -0.6 % / -5.2 % | -1.6 % / -2.5 % | +0.5 % / -6.5 % |
| macOS Apple Silicon | +0.3 % / -1.3 % | -30.4 % / -22.0 % | -10.8 % / -6.9 % | -1.1 % / +0.8 % | -1.4 % / -2.2 % | -0.1 % / -2.1 % |
| WebAssembly SIMD | +0.6 % / +2.1 % | -48.3 % / -43.8 % | -9.2 % / -6.5 % | -1.9 % / +3.5 % | -0.2 % / +1.5 % | +0.3 % / -1.0 % |
| Poste local · Windows x64 | +15.2 % / +8.9 % | -23.0 % / -19.5 % | -4.6 % / -1.5 % | -2.6 % / +3.8 % | -0.1 % / -2.4 % | -0.4 % / -2.0 % |
| Poste local · WebAssembly SIMD | -3.2 % / -3.2 % | -43.4 % / -35.0 % | -6.9 % / -11.0 % | -2.5 % / -0.7 % | +2.9 % / +2.9 % | -3.7 % / +9.3 % |

### Trois bandes selon la position des coefficients

Essai complémentaire sur Windows local, trois campagnes directes par moteur, dans l’onglet « Trois bandes ». Pour [bands.m](../test/perf/bands.m), les indices de ligne restent 3, 72 et 118 et les valeurs suivent les mêmes formules. Seules les trois colonnes sont déplacées. Chaque série conserve les 30 itérations de chauffe et les 300 mesures alternées avec égalité des sorties. L’ordre des quatre scénarios tourne d’une campagne à l’autre. L’empreinte des données de sortie du témoin correspond à celle du cas initial.

| Colonnes de A | Natif | WebAssembly |
|---|---:|---:|
| 41, 20, 1 · témoin rejoué | −0,5 % / −1,7 % | −0,7 % / −26,2 % |
| 1, 2, 3 | +0,8 % / −5,0 % | +0,5 % / +0,8 % |
| 64, 65, 66 | −2,9 % / +3,2 % | −3,6 % / −8,5 % |
| 126, 127, 128 | −1,2 % / −2,4 % | −5,3 % / −17,8 % |

Le témoin natif varie de −4,8 % à +3,2 % en médiane sur les nouveaux passages, contre +15,2 % pour la médiane des écarts de la première série du poste local. Les deux séries restent disponibles séparément dans le rapport et le JSON. La position des modifications ne suffit pas à expliquer la dispersion. La lenteur initiale reste à reproduire sur un poste réservé.

### Transformées à entrées variables

| Moteur | 315 | 997 | 1 025 | 2 048 |
|---|---:|---:|---:|---:|
| Windows x64 | -1.3 % / -6.7 % | -2.2 % / -1.2 % | -1.7 % / -12.0 % | -0.6 % / +1.7 % |
| Linux x64 | -1.1 % / -0.4 % | -2.5 % / -2.0 % | -0.6 % / -0.3 % | -1.0 % / -2.2 % |
| Linux ARM64 | -1.2 % / +0.4 % | -0.6 % / -2.2 % | -0.2 % / +1.0 % | -0.4 % / +0.2 % |
| macOS Intel | +0.7 % / +1.0 % | -0.6 % / -5.2 % | -0.8 % / -3.0 % | -0.3 % / -3.0 % |
| macOS Apple Silicon | -1.9 % / -0.5 % | -1.1 % / +0.8 % | +0.6 % / +2.9 % | -3.6 % / -14.0 % |
| WebAssembly SIMD | -2.4 % / +1.5 % | -1.9 % / +3.5 % | -2.6 % / -6.3 % | -3.4 % / +1.7 % |
| Poste local · Windows x64 | -0.9 % / +8.9 % | -2.6 % / +3.8 % | -1.7 % / -1.5 % | -0.7 % / -9.0 % |
| Poste local · WebAssembly SIMD | -3.3 % / +6.4 % | -2.5 % / -0.7 % | -3.0 % / +2.9 % | -3.1 % / -11.7 % |

Les [nouveaux scénarios](../test/perf/extra055.json) complètent les cas communs. Les quatre tailles de FFT sont aussi couvertes par un [script distinct de parité MATLAB](../test/parity/spectral055.m). Les deux tests répondent à des questions différentes. L’égalité entre versions ne suffit pas pour garantir la justesse mathématique.

## Workers Windows sur GitHub

| Scénario | WebAssembly | Natif |
|---|---:|---:|
| Démarrage et premier scalaire | +1.3 % / +2.8 % | -2.0 % / +2.5 % |
| Scalaire à chaud | -0.4 % / -2.0 % | -0.3 % / -2.9 % |
| Boucle et condition | -1.4 % / +33.9 % | +0.2 % / +3.0 % |
| Produit 128 × 128 | -3.7 % / -52.5 % | -0.1 % / -3.6 % |
| Produit 256 × 256 | +2.7 % / +48.5 % | -2.0 % / +5.2 % |
| Puissance matricielle | -2.5 % / +93.6 % | -1.2 % / +0.4 % |
| FFT fixe | -0.7 % / -4.4 % | +2.2 % / +0.5 % |
| Filtrage | -1.5 % / -18.9 % | +1.4 % / -2.9 % |
| SVD fixe | -1.0 % / +34.5 % | +0.5 % / +3.8 % |
| Réponse indicielle | +1.9 % / -0.0 % | +0.1 % / +2.1 % |
| Boucle de rétroaction MDL | -1.6 % / +2.5 % | -0.6 % / -0.2 % |
| Produit variable | -9.8 % / -10.7 % | -2.8 % / -5.9 % |
| FFT à une fréquence variable | -0.2 % / -14.7 % | +0.1 % / +6.2 % |
| Système linéaire | -0.2 % / -26.3 % | -0.3 % / -5.1 % |
| Produits vectoriels | -1.0 % / +12.9 % | +0.0 % / -2.6 % |
| FFT à deux fréquences variables | -4.3 % / +11.2 % | +1.9 % / +9.0 % |
| FFT complexe 997 | +0.2 % / +0.3 % | -3.8 % / -1.7 % |
| SVD variable | +1.3 % / +2.7 % | -1.0 % / +1.6 % |
| SVD et rang | -3.8 % / +3.2 % | -2.8 % / -4.9 % |
| Simulation à horizon variable | -26.8 % / -39.7 % | -17.1 % / -14.8 % |
| Produit à trois bandes variables | +2.5 % / -8.3 % | -0.8 % / +7.5 % |
| Diffusion périodique | -1.1 % / +7.8 % | -0.3 % / -4.4 % |

Le démarrage natif présente un écart médian de −2,0 % par paire, malgré des temps agrégés de 43,13 puis 43,22 ms. Changer d’hôte modifie la ligne de base et peut inverser le signe de ces deux statistiques.

### Démarrage et mémoire

Les temps à froid vont de la création du worker au retour du premier scalaire. Les valeurs sont les médianes des trois campagnes pour chaque version. La RSS correspond à un instantané de Node après cinq produits de taille 256 dans un processus neuf. Elle exclut le processus Rust natif. Elle ne permet pas de déduire le pic d’allocation ni de comparer la mémoire totale des deux moteurs.

| Moteur | Démarrage médian en ms, 0.54 → 0.55 | P95 en ms | RSS en Mio |
|---|---:|---:|---:|
| WebAssembly | 42,86 → 43,42 | 48,90 → 44,17 | 78,7 → 78,8 |
| Natif | 43,13 → 43,22 | 43,64 → 45,11 | 60,0 → 60,0 |

## Profilage local de la simulation

Deux workers profilés traitent le [même modèle](../examples/feedback.mdl) à pas de 0,01. Après 20 passages de chauffe, les 200 paires ont produit des sorties binaires identiques. La durée fixe est de deux secondes. La durée variable augmente de 0,01 seconde par passage. Les valeurs sont des médianes en microsecondes. Les quantiles de chaque étape ne s’additionnent pas. Le rapport donne aussi les mesures à durée fixe et les P95.

| Étape à durée variable | Portable 0.54 → 0.55 | Natif 0.54 → 0.55 |
|---|---:|---:|
| Envoi vers le worker | 38,40 → 38,30 | 29,50 → 30,80 |
| Entrée WebAssembly | 13,35 → 12,55 | — |
| Attente interne native | — | 2,50 → 2,80 |
| Appel Rust dans WebAssembly | 160,95 → 80,20 | — |
| Aller-retour avec l’exécutable | — | 238,25 → 182,20 |
| Sortie WebAssembly | 13,45 → 11,90 | — |
| Retour du worker | 54,50 → 50,80 | 38,95 → 37,95 |
| Décodage | 48,25 → 46,85 | 39,95 → 37,05 |

À durée fixe, l’appel Rust portable passe de 4,20 à 4,20 µs et l’aller-retour natif de 118,30 à 123,10 µs. Une seule campagne locale avec worker a été menée sur un poste chargé. Les valeurs locales restent séparées de celles des runners GitHub. Les mesures excluent l’activation complète de VS Code, la mise en page et le rendu graphique.

## Reproduction et intégrité

[VSIX 0.54](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50827318322) · [VSIX 0.55](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157625) · [Campagne 1](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50850463647) · [Campagne 2](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50850682968) · [Campagne 3](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50851389005)

Les empreintes des cinq exécutables natifs mesurés ont été comparées à celles des binaires contenus dans les VSIX de chaque version. Le worker et le WebAssembly ont aussi été vérifiés pour les deux éditions utilisées sous Windows. Les campagnes directes alternent l’ordre des versions à chaque itération. Elles comparent chaque sortie binaire, avec 30 passages de chauffe puis 300 chronométrés par version et scénario, 11 scénarios natifs et 13 portables. Les cas oscillateur et simulation ne passent pas par la même interface. Le scénario de simulation binaire à horizon variable avec worker a été mesuré uniquement sur Windows.

Les campagnes avec worker alternent aussi les versions. Elles utilisent 11 démarrages à froid par version et trois blocs de 5 échauffements puis 31 mesures par scénario à chaud. Chaque campagne Windows avec worker a vérifié 6 861 539 valeurs par moteur et l’écart maximal observé est nul. Les 11 démarrages ne suffisent pas à caractériser les latences rares. Les P95, en particulier, varient avec l’hôte et sa charge. Les trois campagnes sont consultables séparément dans le rapport.

La première tentative du troisième passage sur macOS Apple Silicon a été annulée faute de runner disponible. La relance de ce seul job a réussi. Le calcul inclut les 15 mesures natives. Le [workflow de comparaison](../.github/workflows/native-pairs.yml) précise les versions des outils et les chemins extraits. Pour le rejouer à la racine du dépôt, décompresser chaque VSIX dans un répertoire distinct contenant extension/out et installer les dépendances de développement de l’extension. Les quatre variables ci-dessous désignent les dossiers des distributions. Le banc des workers vérifie les versions des quatre manifestes et s’exécute sous Windows x64. Choisir un répertoire de sortie vierge pour chaque passage.

```powershell
$env:MFV_COMPARE='055'
python test/perf/pipes051.py $native54 $native55
node test/perf/direct054.cjs $portable54 $portable55
node test/perf/compare046.cjs $portable54 $portable55 $native54 $native55 "$sortie/bench.html"
```

Pour isoler les étapes, utiliser le [protocole de profilage](controle-054.md) avec les numéros 54 et 55. La [campagne Linux](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50848157355) compare séparément MATLAB à la version 0.55 sur 16 scénarios. Le workflow numérique reconstruit ses VSIX portable et Linux à partir du même commit. Leurs SHA-256 d’archive diffèrent de ceux du workflow de distribution. La comparaison MATLAB est donc rattachée au code de cette version. Les campagnes alternées portent quant à elles sur les paquets distribués. Le détail des configurations est dans le [tableau de référence](performances.md).

## Vérifier l’archive des mesures

Lancer ce script Python 3.10 ou plus récent depuis la racine du dépôt. Il vérifie l’identité entre le JSON et la copie embarquée, les tailles des séries et la cohérence des empreintes des réponses. Il recalcule les principaux écarts à partir des mesures enregistrées. Les comparaisons effectives des réponses et les contrôles de référence demandent de rejouer les bancs.

```python
from pathlib import Path
import base64, gzip, json, re, statistics

raw = Path("docs/benchmark-055.json").read_bytes()
html = Path("docs/performances-055.html").read_text(encoding="utf-8")
encoded = re.search(r"atob\('([A-Za-z0-9+/=]+)'\)", html).group(1)
assert gzip.decompress(base64.b64decode(encoded)) == raw
d = json.loads(raw)
assert len(d["workers"]) == len(d["campaigns"]) == 3
for engine in ("wasm", "native"):
    for w in d["workers"]:
        cases = w[engine]["samples"]
        assert len(cases) == 22
        assert sum(c["verified"] for c in cases.values()) == 6861539
        for key, c in cases.items():
            assert c["maxAbs"] == 0
            assert all(len(t["raw"]) == (11 if key == "cold" else 93) for t in c["timing"])
    for metric in ("p50", "p95"):
        pairs = [w[engine]["samples"]["varysim"]["timing"] for w in d["workers"]]
        print(engine, metric, statistics.median(100*(b[metric]/a[metric]-1) for a,b in pairs))
for target, runs in d["direct"].items():
    assert len(runs) == 3
    for run in runs:
        assert len(run["cases"]) == (13 if target.startswith("wasm") else 11)
        for key, c in run["cases"].items():
            assert c["digest"] == runs[0]["cases"][key]["digest"]
            if target.startswith("wasm"):
                assert c["digest"][0] == c["digest"][1]
            for t in c["ms"]:
                assert len(t["raw"]) == 300
                assert abs(statistics.median(t["raw"]) - t["p50"]) < 1e-9
    for key in ("primefft", "columns055", "bands"):
        pairs = [r["cases"][key]["ms"] for r in runs]
        print(target, key, statistics.median(100*(b["p50"]/a["p50"]-1) for a,b in pairs))
```
