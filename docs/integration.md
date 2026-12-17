# Bibliothèques et intégration dans VS Code

## Réutiliser des fonctions et des blocs

1. Dans un espace de travail de confiance, ouvrez la palette de commandes et choisissez **MATLAB: Activer une toolbox (.mltbx, .mlappinstall ou .zip)** ou **MATLAB: Activer un dossier de fonctions et de blocs**. Sélectionnez une source locale de confiance et vérifiez le bilan avant de confirmer.
2. **MATLAB: Parcourir la toolbox active** ouvre une source ou un modèle. Dans un script, appelez une fonction par son nom. Par exemple, placez le code ci-dessous dans `triple.m` dans un dossier séparé, activez ce dossier et lancez `a = triple(7)` dans un autre fichier. Le résultat attendu est 21.
3. Dans l’éditeur de diagrammes, **+ Bloc externe** propose les blocs et sous-systèmes modifiables d’un fichier `.mdl` ou `.slx`. Choisissez le modèle dans la bibliothèque active ou sur disque, puis branchez la copie. Le modèle d’origine reste intact. La copie ne suit pas les changements de la bibliothèque.
4. **MATLAB: Désactiver la toolbox** retire les sources disponibles. Une seule bibliothèque reste active en mémoire par fenêtre. Les fonctions du dossier du script ont priorité.

```matlab
function y = triple(x)
    y = 3*x;
end
```

Le bilan compte des **candidats**. Ouvrir un modèle ne garantit ni son import dans l’éditeur ni sa simulation. Les installateurs, MEX natifs, fichiers P-code, scripts de démarrage et callbacks de masque ne sont pas exécutés. Les blocs physiques pris en charge se simulent dans la visionneuse.

## Connecter une autre extension VS Code

Les contributions ciblant le langage `matlab` peuvent utiliser le même document. Pour intégrer le moteur, déclarez `"extensionDependencies": ["MariusYvard.matlab-free-vscode"]` dans votre manifeste et appelez l’API depuis votre extension de bureau.

```js
const api = await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
if (api.apiVersion === 1) {
    const result = await api.evaluate('answer = 6 * 7')
    console.log(result.text)
}
```

Chaque appel utilise une session indépendante. L’API expose aussi `inspectMat`, `readDiagram` et `simulate`. Les extensions qui exigent un service, une licence ou une API propriétaire conservent ces dépendances.

## Créer un diagramme de blocs dans VS Code

Dans la palette de commandes, choisissez **MATLAB: Nouveau diagramme de blocs**. Sélectionnez un système de départ ou un diagramme vide et choisissez un nouveau fichier local `.mdl`. Vous pouvez aussi télécharger [le schéma de départ](../examples/diagramme.mdl) et utiliser **MATLAB: Modifier un diagramme de blocs**.

1. Glissez un bloc depuis la bibliothèque vers la grille ou double-cliquez sur une zone vide pour y insérer un bloc. Appuyez sur `/` pour chercher un nom français ou un type anglais, puis sur Entrée pour le placer. Sélectionnez le bloc pour régler ses propriétés.
2. Cliquez sur une sortie à droite, puis sur une entrée à gauche. Un clic sur un fil le retire. Plusieurs fils peuvent partir d’une même sortie. Un nouveau fil sur une entrée remplace le précédent.
3. Reliez un oscilloscope, choisissez la durée et le pas, puis cliquez sur **Simuler**. Dans l’exemple, avec un gain de 2, la sortie à 5 s est proche de 1,978.
4. Cliquez sur **Enregistrer**. Pour reprendre le travail, faites un clic droit sur le fichier dans l’explorateur et choisissez **MATLAB: Modifier un diagramme de blocs**.

![Éditeur de blocs et simulation intégrée](editor.png)

Essayez le modèle **Boucle PID** ou recherchez `commutateur`, `abs`, `produit` ou `horloge`. Avec un bloc sélectionné, **Dupliquer** (`Ctrl+D`) reprend ses réglages sans ses fils. **Disposer** réorganise le schéma. Les boutons **Annuler** et **Rétablir** conservent jusqu’à 80 modifications dans la vue.

Pour partir d’un fichier existant, faites un clic droit sur un `.mdl` ou un `.slx` puis choisissez **MATLAB: Créer une copie modifiable du diagramme**. Choisissez le système à reprendre et un nouveau fichier `.mdl`. La copie conserve les sous-systèmes compatibles ayant chacun 1 à 4 entrées et 1 à 4 sorties. Si la hiérarchie ne peut pas être reprise, l’éditeur peut proposer une copie aplatie des calculs reconnus. Elle laisse les styles, annotations, scripts et réglages du solveur dans le fichier original. Les paramètres externes et les blocs hors catalogue peuvent empêcher la conversion. Essayez avec [une boucle de régulation](../examples/feedback.mdl) ou [deux sous-systèmes imbriqués](../examples/hierarchie.mdl).

L’ouverture ordinaire reste en lecture seule. La compatibilité des fichiers produits avec l’éditeur Simulink d’origine n’a pas été vérifiée.
