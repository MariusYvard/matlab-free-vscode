# MATLAB Free

Par **Marius Yvard**.

Exécutez un fichier `.m`, vérifiez les données d'un fichier `.mat` ou récupérez le code d'un Live Script `.mlx` dans VS Code. Le moteur Rust est inclus et fonctionne localement sur la version bureau de VS Code.

## Premier essai

Dans un dossier de confiance, créez un fichier `mesures.m`. Collez ce script puis lancez **MATLAB: Exécuter le fichier en Rust** dans la palette de commandes.

```matlab
samples = [-2 3 NaN 0 4 Inf];
valid = isfinite(samples) & samples > 0;
kept = samples(valid);
power = sum(kept.^2)
plot(kept)
```

La sortie indique `power = 25`. La courbe relie les deux mesures retenues, 3 et 4. Utilisez **MATLAB: Afficher les variables Rust** pour inspecter les résultats.

| Action | Windows et Linux | macOS |
|---|---|---|
| Exécuter la sélection ou la ligne | Ctrl+Entrée | Cmd+Entrée |
| Exécuter la section délimitée par `%%` | Ctrl+Alt+Entrée | Cmd+Alt+Entrée |
| Exécuter le fichier | Ctrl+Maj+Entrée | Cmd+Maj+Entrée |

## Moteur intégré

Les fichiers, les sections et les sélections partagent la même session locale.

- **Rust** prend en charge les matrices 2D, le calcul complexe, les FFT, les masques logiques, les cellules, les structures scalaires, les fonctions locales, voisines et anonymes simples.
- **Fichiers MAT**. Ouvrez un fichier pour l'inspecter. L'import remplace la session Rust après confirmation. L'écriture utilise le format Level 5. La lecture v7.3 est partielle. Pour exporter des résultats sans les fonctions anonymes, retirez les variables concernées avec `clear nom`.
- **Live Scripts**. L'extension extrait les paragraphes de code dans un nouveau document. Relisez le code avant de l'exécuter.

Exécutez uniquement des scripts et des fonctions de confiance. Le moteur embarqué couvre un sous-ensemble du langage. Les classes, Simulink, les toolboxes propriétaires et les tableaux de plus de deux dimensions restent hors périmètre.

Extension indépendante et non officielle.

[Code source et exemples](https://github.com/MariusYvard/matlab-free-vscode) · [Signaler un problème](https://github.com/MariusYvard/matlab-free-vscode/issues)
