# Architecture et reprise · audit 0.57.0

L’arbre [702fc1c](https://github.com/MariusYvard/matlab-free-vscode/commit/702fc1c7861bcdadd9743a983f38841925c5215f) contient 877 fichiers et 95 263 169 octets de blobs avant le présent bilan. Cette mesure inclut les rapports antérieurs et les jeux de tests. Elle ne mesure ni le poids d’un VSIX ni la mémoire en exécution.

| Contrôle | [0.55](architecture-055.md) | [0.56](architecture-056.md) | 0.57 |
|---|---:|---:|---:|
| Modules TypeScript des trois entrées | 44 | 45 | 46 |
| Liens internes | 88 | 90 | 92 |
| Cycles statiques à l’exécution | 0 | 0 | 0 |
| Opérations du protocole | 35 | 36 | 36 |
| En-têtes de réponse | MFV1 | MFV1 et MFV2 | MFV1 et MFV2 |

Depuis la racine, exécuter `node test/bundles.cjs` après installation des dépendances de développement puis `python test/protocol.py`. Le premier contrôle examine les imports retenus par le bundler. Les communications entre processus, les dépendances dynamiques et les types effacés lui échappent. Le second contrôle la correspondance des opérations. Le workflow de publication reste inchangé.

## Du point d’arrêt à la reprise

```mermaid
sequenceDiagram
  participant V as Variables DAP
  participant D as Debugger
  participant E as Session Rust
  V->>D: setVariable avec référence et texte
  D->>D: Vérifier arrêt, confiance, trame, type et taille
  D->>E: Lire la matrice binaire
  D->>E: Modifier une cellule avec état attendu
  alt Trame et contenu valides
    E-->>D: Modification terminée
    D->>D: Invalider aperçu et révision précédente
    D-->>V: Valeur numérique
  else Conflit
    D-->>V: Refus
  end
```

Le [débogueur](../extension/src/Debugger.ts) partage la transaction de l’éditeur de matrices. Un verrou exclut deux écritures simultanées. La reprise attend sa libération et les références aux enfants expirent. Le plafond de 65 536 doubles borne le coût de la relecture. Le mécanisme ne fournit ni débogage inverse ni édition arbitraire de champs d’objets.

## Trois états à distinguer

1. **Session de calcul.** Le [worker](../extension/src/worker.ts) garde le journal des mutations natives réussies. Les sources courtes admissibles de 4 096 unités UTF-16 au plus sont conservées comme chaînes. Le budget les compte en octets UTF-8. Les seuils restent 1 024 entrées ou 32 Mio. Le chemin de reprise rejoue le journal avant de poursuivre sur WebAssembly. Le journal en mémoire ne survit pas à la fermeture de VS Code. Voir les [conditions de sauvegarde sur disque](workers-056.md).
2. **Résultat de commande.** Le cache des répétitions de la 0.56 reste distinct de l’optimisation de [Native](../extension/src/Native.ts). Sur une exécution silencieuse admissible, le processus Rust a déjà répondu quand le client compare le JSON reçu, limité à 8 192 octets. La réutilisation évite un décodage. La capture des temps MFV2 et le transfert binaire restent séparés.
3. **Données externes.** Le [lecteur CSC](../extension/src/HdfSparse.ts) isole la sélection, la validation des indices et la densification locale. L’aperçu d’une structure ne crée aucune variable. L’import explicite refuse un nom occupé ou une source modifiée et ne réécrit pas le fichier. Les [budgets](donnees-057.md) bornent le travail par requête. La vérification des colonnes consultées ne certifie pas le reste du fichier.

## Risques à suivre

- L’essai des points conditionnels est désormais lié à la session suivie par l’adaptateur. Une réussite ne démontre pas la cause du précédent échec intermittent. Conserver l’ordre des réponses et tester plusieurs cycles ouverture, arrêt et reprise sur une même fenêtre.
- Un avertissement `DisposableStore` a été observé 93 ms après la sortie normale de l’hôte portable compilé localement. Avec le VSIX portable GitHub, le parcours de navigation a réussi puis l’hôte d’extension a quitté avec le code 0 à 11 h 02 min 27,399 s UTC. À 11 h 02 min 27,477 s, le journal AgentHost de VS Code a signalé `MessagePortProtocolServer is disposed`. Les deux signaux sont postérieurs aux assertions. Leur origine et leur éventuel lien restent à établir.
- Les mises à jour de produit à deux opérandes conservent de l’état entre deux calculs. Les [tests de refus et de résultat complet](calcul-057.md) sont essentiels. Une baisse du nombre de copies ne garantit pas une baisse du P95 dans le worker.
- Les références de simulation couvrent des équations et des schémas numériques déterminés. Le bilan d’énergie est une quadrature des signaux du solveur. Un résidu varie avec le pas et les événements. Voir le [périmètre et les contrôles indépendants](simulation-057.md).
