# Comparaison locale de MATLAB Free 0.45.2 et 0.46.0

[Rapport interactif autonome](performances-046.html) · [Programme de mesure](../test/perf/compare046.cjs) · [Méthode des essais MATLAB sous Linux](performances.md)

Ouvrir le fichier HTML localement dans un navigateur. Les filtres permettent de choisir le moteur, la médiane ou le 95ᵉ percentile et de trier les variations. Le bouton de téléchargement fournit les mesures brutes, les versions et les empreintes SHA-256 des fichiers de calcul utilisés.

## Périmètre

Le programme exécute les workers de quatre VSIX extraits sous Windows x64, en forçant séparément WebAssembly et le binaire Rust. Il confirme le moteur actif pour chaque session. Le temps inclut la communication entre Node et le worker, les éventuels échanges avec le processus natif et la réponse au script. L’activation de VS Code, la sélection automatique du moteur par la session, les caches du panneau, le rendu, l’analyse de compatibilité et le débogueur sont hors périmètre.

- À froid, onze nouveaux workers par version reçoivent chacun une première affectation scalaire. Le chronomètre part avant la création du worker et s’arrête à sa première réponse. Les caches de fichiers du système peuvent rester chauds.
- À chaud, chaque scénario emploie une paire de sessions distinctes et persistantes. Trois séries comportent chacune cinq passages de chauffe et 31 mesures. Les versions alternent en première et seconde position. Les percentiles sont interpolés linéairement au rang `(n − 1) × p` parmi les 93 valeurs conservées.
- Les quinze scripts du [banc existant](../test/perf/) sont conservés. Une affectation scalaire, une boucle conditionnelle de 32 tours dont le résultat doit être 256 et le [modèle de rétroaction](../examples/feedback.mdl) complètent les cas à chaud. Le modèle est lu avant mesure et simulé sur 2 s avec un pas de sortie de 0,01 s. Le décodage des traces est inclus. Le modèle de décroissance du banc MATLAB et Simulink reste spécifique à ce dernier.
- Le programme contrôle les dimensions, le nombre de composantes, les valeurs finies et les écarts. Le seuil par composante vaut `2e-9 + 2e-7 × abs(référence)`. Pour les calculs variables, le transfert et la vérification des résultats suivent chaque paire mesurée, hors chronomètre. Pour les scripts fixes, ils suivent la dernière paire de chaque série. Chaque trace de simulation et chaque premier calcul sont contrôlés. Le rapport est écrit uniquement après validation de toutes les séries.
- La mémoire est la taille résidente du processus Node et de ses threads avant et après cinq produits de matrices 256 × 256 dans un hôte neuf. Cette observation ponctuelle exclut le processus Rust enfant, ne mesure aucun pic et ne permet pas de comparer l’empreinte totale des deux moteurs.

Le contrôle par rapport à la version précédente peut reproduire une même erreur dans les deux versions. La validation indépendante avec MATLAB relève du [workflow numérique](../.github/workflows/numerical.yml). Les durées Windows locales et celles des agents Linux ne sont pas directement comparables.

## Reproduire sur Windows x64

Utiliser Node 24, les dépendances de développement de l’extension et les quatre VSIX de confiance. La commande suivante suppose un dossier voisin du dépôt par version, nommé par exemple `MATLAB-Free-0.46.0-VSIX`. Depuis la racine du dépôt sous PowerShell 7, exécuter ce bloc.

```powershell
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $root | Out-Null
foreach ($version in '0.45.2', '0.46.0') {
    foreach ($suffix in '', '-win32-x64') {
        $vsix = Resolve-Path "../MATLAB-Free-$version-VSIX/matlab-free-vscode$suffix-$version.vsix"
        [IO.Compression.ZipFile]::ExtractToDirectory($vsix.Path, "$root/$version$suffix")
    }
}
node test/perf/compare046.cjs "$root/0.45.2" "$root/0.46.0" `
    "$root/0.45.2-win32-x64" "$root/0.46.0-win32-x64" "$root/rapport.html"
if ($LASTEXITCODE -ne 0) { throw 'Échec des contrôles' }
Write-Output "$root/rapport.html"
```

Le rapport est autonome. Les liens relatifs vers la documentation et le script supposent qu’il se trouve dans le dossier `docs` du dépôt.
