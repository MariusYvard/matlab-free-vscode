# Publier MATLAB Free sur le Marketplace VS Code

Le paquet déclare l'identifiant `MariusYvard.matlab-free-vscode`. Il contient une [fiche](../extension/README.md) et un [historique](../extension/CHANGELOG.md). La création d'un tag GitHub produit une release GitHub. Le [workflow Marketplace](../.github/workflows/publish-marketplace.yml) exige un déclenchement manuel distinct.

## Première configuration

1. Ouvrir la [gestion des éditeurs](https://marketplace.visualstudio.com/manage) avec le compte Microsoft qui doit posséder l'extension. Vérifier les droits sur l'éditeur `MariusYvard` ou le créer si l'identifiant est disponible. L'identifiant de l'éditeur est définitif. Si un autre nom est choisi, adapter `publisher` dans le manifeste, le contrôle du VSIX et cette documentation, puis reconstruire.
2. Relire les modifications et intégrer la branche testée à `main`. Dans GitHub, créer l'environnement `marketplace` dans **Settings → Environments**. Limiter les déploiements à `main` et, si disponible, ajouter une approbation de publication.
3. Dans l'éditeur Marketplace, ouvrir **Trusted Publishing → Create**. Choisir un nom de règle puis saisir les valeurs exactes ci-dessous.

| Champ | Valeur |
|---|---|
| Repository owner | `MariusYvard` |
| Repository | `matlab-free-vscode` |
| Workflow | `publish-marketplace.yml` |
| Environment | `marketplace` |

La configuration s'appuie sur [Trusted Publishing de Microsoft](https://code.visualstudio.com/api/working-with-extensions/publishing-extension#_publish-with-github-actions-and-trusted-publishing). Seul le job de publication obtient le droit de demander un jeton OIDC. Aucun jeton permanent à stocker dans GitHub.

## Publier une version

1. Vérifier la version dans `extension/package.json` et le verrou npm, mettre à jour le journal puis valider le VSIX en profil isolé. Si ce numéro a déjà été publié, l'incrémenter avant de reconstruire le paquet.
2. Dans **Actions → Publish VS Code Marketplace → Run workflow**, sélectionner `main` et saisir le numéro exact sans préfixe, par exemple `0.12.0`. Cette action engage une publication publique. Le workflow relance la CI, télécharge le VSIX de cette même exécution et vérifie son identité avant de le publier via `vsce publish --oidc --packagePath`.
3. Vérifier le traitement sur le portail de l'éditeur. Une fois la version disponible, contrôler la [fiche attendue](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode) puis rechercher `@id:MariusYvard.matlab-free-vscode` dans les extensions de VS Code. Installer dans un nouveau profil et rejouer [filter.m](../examples/filter.m).

La réussite du build et la présence du VSIX dans GitHub Actions confirment uniquement la création du paquet. Le premier échange OIDC et la validation par le Marketplace exigent la configuration de l'éditeur et une publication réelle.
