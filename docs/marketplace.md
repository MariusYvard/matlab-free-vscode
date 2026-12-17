# Publier MATLAB Free sur le Marketplace VS Code

[Ouvrir la publication dans GitHub Actions](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/publish-marketplace.yml) · [Voir la fiche publique](https://marketplace.visualstudio.com/items?itemName=MariusYvard.matlab-free-vscode)

Le workflow manuel utilise les six VSIX déjà testés sur `main`. Un push, un tag ou une release GitHub ne déclenche aucun envoi au Marketplace.

## Publier une nouvelle version

1. Mettre à jour la version dans [package.json](../extension/package.json) et le verrou npm, puis le [journal des versions](../extension/CHANGELOG.md). Le [README de l’extension](../extension/README.md) fournit le texte de la fiche publique.
2. Pousser sur `main` et attendre le succès de [Build & Release VSIX](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/build-vsix.yml?query=branch%3Amain).
3. Dans [Publish VS Code Marketplace](https://github.com/MariusYvard/matlab-free-vscode/actions/workflows/publish-marketplace.yml), cliquer sur **Run workflow**, garder `main` et saisir la version exacte sans `v`.
4. Pour un contrôle seul, laisser la case décochée. Pour un envoi public, cocher **Publier les six VSIX sur le Marketplace**. Cliquer sur **Run workflow**.
5. Lire le récapitulatif de l’exécution pour retrouver la compilation et les six empreintes SHA-256. Après un envoi, vérifier la validation de chaque édition dans le [portail de l’éditeur](https://marketplace.visualstudio.com/manage/publishers/MariusYvard). Microsoft traite chaque fichier séparément.

Les six éditions partagent le même identifiant et la même version. VS Code sélectionne le VSIX compatible avec la plateforme. Pour vérifier l’installation, rechercher `@id:MariusYvard.matlab-free-vscode` dans un profil vierge, installer, exécuter le [premier script](../README.md#premier-script) et lancer **MATLAB: Afficher le moteur actif**.

## Contrôles et reprise

- **Compilation** — Le [workflow](../.github/workflows/publish-marketplace.yml) sélectionne la dernière compilation réussie du dépôt sur `main` déclenchée par push ou manuellement. Il contrôle l’ascendance Git et les changements du moteur, de l’extension, de la licence, des tests, de l’interopérabilité, des exemples et des deux workflows de compilation. Si nécessaire, relancer **Build & Release VSIX** sur `main`. GitHub conserve les artefacts 14 jours.
- **Lot** — Le [contrôle des VSIX](../test/check_vsix.py) vérifie notamment l’identité, la version, le WebAssembly, les fichiers obligatoires et les exécutables des cinq plateformes. Une édition manquante ou incompatible bloque le lot entier avant l’envoi.
- **Envoi** — Le job de publication recharge les fichiers de la même compilation et compare leur empreinte globale avant de lancer `vsce publish --oidc --skip-duplicate --packagePath`. En cas d’interruption, vérifier les éditions reçues et relancer **la même exécution** avec les mêmes artefacts. Les couples version et plateforme déjà présents sont ignorés. Pour corriger un paquet publié, incrémenter la version.
- **Secours manuel** — Dans les artefacts de la compilation, l’archive sans suffixe de plateforme contient le portable et Linux x64. Les autres contiennent Windows x64, Linux ARM64, macOS Intel et Apple Silicon. Décompresser les archives, puis utiliser **Update** sur la fiche **MATLAB Free** pour chaque VSIX manquant de la même version.

## Accès de publication

La règle [Trusted Publishing](https://marketplace.visualstudio.com/manage/publishers/mariusyvard/trustedpublishing) de l’éditeur `MariusYvard` associe le dépôt `MariusYvard/matlab-free-vscode` au fichier `publish-marketplace.yml` et à l’[environnement GitHub marketplace](https://github.com/MariusYvard/matlab-free-vscode/settings/environments), limité à la branche `main`. Seul le job `publish` peut demander une identité OIDC. Aucun jeton personnel à enregistrer. Protéger les droits d’écriture sur `main` et les modifications du workflow.

Le [contrôle de la 0.45.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50102408043) a vérifié les six fichiers de la [compilation publiée manuellement](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50089436605). Le job `publish` a été ignoré. Ce mode ne teste ni l’échange OIDC ni l’acceptation d’une nouvelle version par Microsoft.

[Documentation Microsoft sur Trusted Publishing](https://code.visualstudio.com/api/working-with-extensions/publishing-extension#_publish-with-github-actions-and-trusted-publishing) · [Éditions par plateforme](https://code.visualstudio.com/api/working-with-extensions/publishing-extension#_platformspecific-extensions)
