# Mesurer deux échantillons dans l’oscilloscope

L’oscilloscope est intégré à la vue du modèle et à l’éditeur de blocs.
Pour essayer, ouvrez [feedback.mdl](../examples/feedback.mdl) et cliquez sur **Simuler**.

1. Cliquez sur la courbe au premier instant à examiner, puis activez **Mesurer**. Les deux curseurs coïncident et les écarts valent zéro.
2. Cliquez au second instant. Le curseur B se place sur l’échantillon le plus proche. La ligne pointillée et les carrés repèrent A. La ligne continue et les disques repèrent B.
3. Lisez **Δt** en secondes et **Δy** pour chaque signal visible. Les deux écarts sont signés et suivent l’ordre B − A. Cliquez sur un nom de signal pour masquer ou retrouver sa mesure.
4. Utilisez **Placer A sur B** pour repartir de l’instant courant, ou **Maj + clic** pour repositionner A. Désactivez **Mesurer** pour revenir au curseur unique.

| Quand le graphique a le focus | Action |
|---|---|
| M | Activer ou désactiver la mesure |
| ← ou → | Reculer ou avancer B d’un échantillon dans la vue |
| Maj + ← ou Maj + → | Reculer ou avancer A d’un échantillon dans la trace entière |
| + ou − | Zoomer ou dézoomer autour de B |
| Échap | Quitter la mesure |
| Origine ou 0 | Tout voir et effacer la mesure |

Un glisser agrandit l’intervalle choisi et positionne B au point de relâchement. Si A sort du cadre, la mention « hors vue » apparaît et les écarts utilisent toujours le même échantillon de référence. Un double-clic, **Tout voir** ou une nouvelle simulation réinitialise les curseurs.

Les écarts sont calculés avant arrondi à partir des instants et valeurs reçus du simulateur, y compris si le pas varie. L’affichage de mesure conserve jusqu’à dix chiffres significatifs. Les valeurs gardent l’unité du signal. Aucune interpolation, conversion d’unité ou sauvegarde des curseurs dans le modèle.

## Vérification

Depuis `extension/`, avec Playwright accessible à Node et Chrome installé, lancer `node test/scope.cjs`. Pour utiliser Chromium, définir `MFV_CHROMIUM` sur son exécutable. Le test charge la vue et injecte deux signaux synthétiques sur une grille irrégulière. Il vérifie notamment des écarts négatifs, le déplacement au clavier et à la souris, le zoom, le masquage, le retour à zéro et un panneau de 320 pixels. Pour tester le JavaScript livré, définir `MFV_TEST_OUT` sur le dossier `extension/out` du VSIX extrait. La comparaison numérique du solveur relève de la suite de parité distincte.
