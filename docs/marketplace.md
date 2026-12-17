# Publier MATLAB Free sur le Marketplace VS Code

La fiche publique vient du [README de l’extension](../extension/README.md) inclus dans le VSIX. Le [README du dépôt](../README.md) reste sur GitHub. Après toute modification de la fiche, reconstruire le paquet avant de le déposer.

## Publication manuelle du VSIX portable

1. Ouvrir [Gérer les extensions](https://marketplace.visualstudio.com/manage) avec le compte Microsoft qui doit détenir la publication.
2. Choisir l’éditeur `MariusYvard`. S’il n’existe pas et si l’identifiant est disponible, sélectionner **Create publisher**, saisir `MariusYvard` dans **ID** et `Marius Yvard` dans **Name**. L’identifiant est définitif. Il doit correspondre au champ `publisher` du [manifeste](../extension/package.json).
3. Récupérer le paquet d’une [compilation réussie](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml?query=branch%3Amain). Dans **Artifacts**, télécharger l’archive sans suffixe de plateforme, puis la décompresser. Pour la version 0.45.0, sélectionner **`matlab-free-vscode-0.45.0.vsix`**. Le second fichier de cette archive cible uniquement Linux x64.
4. Pour une première publication, sélectionner **New extension → Visual Studio Code**. Pour une mise à jour, ouvrir le menu de la fiche existante et choisir **Update**. Vérifier au préalable que la version est supérieure à celle déjà publiée.
5. Déposer le VSIX portable. Vérifier le nom **MATLAB Free**, l’éditeur et la version avant de confirmer l’envoi. Cette opération soumet l’extension au Marketplace. La méthode manuelle ne nécessite aucun jeton personnel.
6. Suivre la validation dans le portail. Une fois la publication acceptée, ouvrir [la fiche publique](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode) et rechercher `@id:MariusYvard.matlab-free-vscode` dans VS Code. Installer dans un nouveau profil et essayer le [premier script](../README.md#premier-script).

Le portable contient le moteur Rust compilé en WebAssembly SIMD. Le dépôt d’un seul VSIX portable ne distribue pas les cinq exécutables natifs. Ils restent disponibles dans les artefacts GitHub tant que ceux-ci sont conservés.

## Autre méthode pour les versions suivantes

Le [workflow de publication](../.github/workflows/publish-marketplace.yml) publie **uniquement le portable**. Un push sur `main` lance les contrôles applicables. Une release GitHub et une publication Marketplace sont deux opérations distinctes.

1. Dans GitHub, créer l’environnement `marketplace` dans **Settings → Environments**. Limiter les déploiements à `main` et ajouter une approbation si elle est disponible.
2. Dans le portail Marketplace, ouvrir l’éditeur, puis **Trusted Publishing → Create**. Donner un nom à la règle et renseigner les valeurs ci-dessous.

| Champ | Valeur |
|---|---|
| Repository owner | `MariusYvard` |
| Repository | `matlab-free-vscode` |
| Workflow | `publish-marketplace.yml` |
| Environment | `marketplace` |

3. Après avoir mis à jour le manifeste, le verrou npm et le journal des versions, ouvrir [Publish VS Code Marketplace](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/publish-marketplace.yml). Sélectionner **Run workflow**, la branche `main` et la version exacte sans `v`. Déclencher cette action uniquement pour une version à publier.
4. Le workflow reconstruit les VSIX, exécute les tests et publie le portable avec `vsce publish --oidc --packagePath`. Contrôler ensuite le traitement dans le portail. Utiliser une seule méthode de publication pour la même version portable.

[Documentation Microsoft sur la publication](https://code.visualstudio.com/api/working-with-extensions/publishing-extension) · [Configuration de Trusted Publishing](https://code.visualstudio.com/api/working-with-extensions/publishing-extension#_publish-with-github-actions-and-trusted-publishing)
