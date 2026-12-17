# Ouvrir des fichiers dans VS Code

Installez une seule édition de MATLAB Free avec **Extensions → … → Installer à partir d’un VSIX**. Ouvrez ensuite votre dossier ou un fichier depuis **Fichier → Ouvrir un fichier**. Dans un espace de travail en mode restreint, l’extension reste désactivée. N’accordez votre confiance qu’aux projets de provenance connue.

| Format | Ouverture et limites |
|---|---|
| `.m` | Éditeur de texte MATLAB, coloration, sections, complétion et diagnostics. Ctrl+Entrée exécute la sélection ou la ligne active. Ctrl+Alt+Entrée exécute la section et Ctrl+Maj+Entrée le fichier. Sur Mac, remplacer Ctrl par Cmd et Alt par Option. Les fichiers de fonctions et de classes se consultent comme les scripts. Appelez une fonction depuis un script avec ses arguments. |
| `.ssc` | Éditeur de texte avec coloration Simscape. La lecture du source n’implique pas que le moteur sache simuler le composant. |
| `.mat` | Inventaire et aperçu des données reconnues. Import explicite dans la session via la commande MATLAB correspondante. Certains objets et jeux HDF5 restent limités aux métadonnées. |
| `.mlx` | Aperçu des fragments de code reconnus. La commande d’extraction crée un nouveau document. La mise en page et les sorties incorporées ne sont pas reproduites. |
| `.fig`, `.slx`, `.mdl` | Reconstruction des figures et diagrammes reconnus. Utiliser une copie modifiable pour un modèle importé, des paramètres inconnus pouvant être perdus. |
| `.mlapp` | Aperçu du sous-ensemble App Designer pris en charge. |
| `.mltbx`, `.mlappinstall` | Inventaire des éléments reconnus dans l’archive, sans installation ni activation. Limite de 32 Mio pour cet aperçu. |
| `.mex` et variantes, `.p` | Identification par suffixe uniquement. Pour .p, utiliser la commande explicite. Aucun chargement de code natif ni déchiffrement. |
| CSV et XLSX | Depuis l’explorateur, utiliser la commande MATLAB d’import d’une matrice. L’éditeur habituel reste disponible. |

Si un autre outil ouvre un fichier, faites un clic droit sur celui-ci puis choisissez **MATLAB: Ouvrir un fichier MATLAB, Simulink ou Simscape**. Pour un script, cette commande change le langage du document ouvert uniquement. Pour un projet mêlant Objective-C et MATLAB, conservez vos associations de fichiers et choisissez le mode de langage dans la barre d’état selon le fichier. La commande ne modifie aucun réglage global.

Ouvrir un fichier ne lance pas ses calculs. Pour un premier essai, ouvrez [normalisation.m](../examples/normalisation.m) et utilisez le bouton d’exécution. Pour les formats binaires, les aperçus disponibles dépendent des structures présentes dans le fichier. [Détail des compatibilités](compatibilite.md).

## Mise en forme des fichiers .m

Vérifiez que la barre d’état affiche **MATLAB**. L’extension fournit une grammaire de coloration, les paires de délimiteurs et des règles d’indentation à la frappe. Pour reprendre un fichier existant, choisissez le nombre d’espaces dans la barre d’état, puis **Ctrl+Maj+P → Réindenter les lignes** (sur Mac, **Cmd+Maj+P**). Vérifiez le résultat avant d’enregistrer. L’opération peut être annulée.

Les règles reconnaissent notamment les blocs `function`, `if`, `else`, `for` et `end`. Elles ne vérifient pas toute la syntaxe. Contrôlez en particulier les blocs sur une seule ligne, les matrices multilignes et les continuations `...`. La 0.39.0 ne fournit pas de formateur pour **Mettre en forme le document** ou la mise en forme à l’enregistrement. Elle ne réécrit pas les espaces entre opérateurs.
