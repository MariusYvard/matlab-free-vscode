# Comparaison Windows de MATLAB Free 0.46.0 et 0.47.0

[Rapport interactif hors ligne](performances-047.html) · [Mesures MATLAB et Simulink sur Linux](performances.md) · [Contrôles ciblés bruts](benchmark-047-control.json)

## Bilan du 18 décembre 2026

Sur Windows x64, les résultats des deux versions sont identiques sur les sorties vérifiées, soit 5 227 115 composantes par moteur et par campagne, répétitions comprises. La dispersion des durées ne permet pas de conclure à une accélération générale. Les contrôles Rust et d’interface ont partagé la machine pendant les mesures. Les campagnes restent séparées dans le rapport et dans son export JSON.

| Campagne | WebAssembly, médiane plus faible | WebAssembly, p95 plus faible | Natif, médiane plus faible | Natif, p95 plus faible |
|---|---:|---:|---:|---:|
| 1 | 9/18 | 10/18 | 10/18 | 12/18 |
| 2 | 9/18 | 11/18 | 8/18 | 5/18 |
| 3 | 8/18 | 6/18 | 13/18 | 10/18 |

Le démarrage du worker portable et son premier calcul ont une médiane plus faible dans les trois campagnes. Les écarts respectifs sont de −29,2 %, −14,6 % et −1,7 %. Le poste, le processus et les caches influencent fortement les observations. Le démarrage de VS Code et le dessin ne sont pas inclus.

## Contrôle des écarts

Les trois premières campagnes donnent des médianes plus élevées sur la simulation portable, la réponse indicielle portable, la FFT portable à deux fréquences et la FFT native de taille 997. Deux séries ciblées ont repris ces quatre cas et un produit matriciel témoin. Les sessions démarrent dans l’ordre inverse lors de la deuxième série. Chaque cellule compare les médianes en millisecondes de la 0.46.0 et de la 0.47.0, toujours dans cet ordre. Chaque paire couvre 604 passages mesurés après chauffe.

| Cas | Ancienne session lancée en premier | Nouvelle session lancée en premier |
|---|---:|---:|
| WebAssembly, simulation | 0,5614 → 0,6403 | 0,6555 → 0,6197 |
| WebAssembly, réponse indicielle | 0,8981 → 0,9523 | 1,3135 → 1,3403 |
| WebAssembly, FFT à deux fréquences | 0,6507 → 0,6174 | 0,8639 → 0,9800 |
| WebAssembly, produit matriciel | 0,3323 → 0,3386 | 0,4255 → 0,4022 |
| Natif, FFT de taille 997 | 0,7767 → 0,7570 | 8,2544 → 8,5541 |
| Natif, produit matriciel | 4,8513 → 4,8433 | 0,8224 → 0,8026 |

La réponse indicielle portable garde une médiane plus élevée dans les deux séries de contrôle, de 6,0 % puis 2,0 %. C’est un risque de régression à isoler sur une machine au repos. Les autres écarts changent de signe. La dispersion de la FFT native de taille 997 et du témoin interdit d’attribuer ces écarts au changement de version seul. Les durées de deux runners Linux différents ne résolvent pas cette incertitude.

## Reproduire

Les VSIX de [0.46.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50262855486) et [0.47.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50268992581) ont été extraits séparément. Chaque chemin fourni au banc contient le dossier extension avec son manifeste et son dossier out. Utiliser uniquement des paquets de confiance.

1. Installer les dépendances de développement avec `npm ci` dans extension. Revenir à la racine du dépôt.
2. Prendre le [banc précédent](../test/perf/compare046.cjs) et en faire une copie dans le même répertoire, nommée compare047.cjs. Dans cette copie, remplacer d’abord 0.46.0 par 0.47.0, puis 0.45.2 par 0.46.0 dans les contrôles de version et les libellés. Conserver les scripts, la méthode de chronométrage et les seuils.
3. Exécuter trois fois `node test/perf/compare047.cjs wasm6 wasm7 native6 native7 campagne.html` avec des noms de sortie distincts. Les 11 lancements à froid et les 18 scénarios à chaud sont gardés. Les percentiles sont interpolés sur les 93 valeurs par scénario à chaud, avec trois séries de cinq passages de chauffe et 31 mesures alternées. Les données de chaque campagne sont disponibles dans le sélecteur du rapport.
4. Le contrôle ciblé conserve uniquement simulation, response, changing et matrix en portable, primefft et matrix en natif. Ignorer le démarrage, prendre quatre séries de dix passages de chauffe et 151 mesures. Inverser les racines lors du second essai, puis remettre les temps dans l’ordre des versions pour la comparaison. Dans les données brutes, order indique l’ordre de démarrage et timing est toujours rangé de la 0.46.0 vers la 0.47.0.

Les traces de simulation intègrent le décodage. Pour les scripts, la lecture des résultats numériques est hors chronomètre. Les contrôles vérifient les matrices variables à chaque paire mesurée et les matrices fixes à la fin de chaque série. La mémoire affichée est une observation ponctuelle du processus Node et de ses threads. Elle exclut le processus enfant Rust et ne mesure pas un pic.
