# MATLAB Free 0.57.0

[Mesures par édition](performances-057.md) · [Rapport interactif à télécharger](performances-057.html) · [Séries brutes](benchmark-057.json) · [Audit d’architecture](architecture-057.md) · [Comparatif des extensions](comparatif-057.md)

Le [contrôle sous MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51038226842) porte sur le [code 702fc1c](https://github.com/MariusYvard/matlab-free-vscode/commit/702fc1c7861bcdadd9743a983f38841925c5215f). Les quatre modes Linux puis les trois modes Windows réussissent chacun les 412 cas, soit 95 978 valeurs. Le maximum d’erreur absolue est de 5,335 × 10⁻¹⁰ pour `control.pulse`. Les neuf tableaux supplémentaires du contrôle multirate et RLC couvrent 6 428 valeurs. Ces deux décomptes restent séparés.

## Tester une hypothèse sans modifier le script

Ouvrir [debug057.m](../examples/debug057.m) dans un dossier de confiance. Ajouter un point d’arrêt sur le calcul de `result`, lancer le débogueur MATLAB Free et poursuivre jusqu’à cette ligne. Dans les variables du débogueur, modifier `gain` pour lui donner la valeur 10. Déplier A, puis modifier la cellule (2,1) et saisir `-4.5`. Exécuter un pas. Le résultat attendu est 5,5 au lieu de 5.

Le débogueur traite ces entrées comme des nombres, sans exécuter de source. L’écriture utilise la transaction binaire de l’éditeur de matrices. Elle vérifie la trame active et le contenu avant de remplacer la cellule. La reprise attend la fin de la modification. Les références aux cellules expirent à la reprise. La saisie se limite aux nombres réels finis des matrices double contenant au plus 65 536 cellules. Les expressions des points d’arrêt restent en lecture seule.

Les contrôles [unitaires](../extension/test/debugger.cjs) couvrent les saisies incorrectes, la confiance, les références anciennes et la concurrence. Le [test dans VS Code](../extension/test/host057.cjs) utilise la session enregistrée par le suivi du protocole de débogage. Les essais conditionnels enregistrent le numéro, la commande et le succès de chaque réponse sans journaliser les sources ni les valeurs. La cause exacte de l’échec intermittent observé en 0.56 reste à établir.

## Lire et simuler

- [Données](donnees-057.md) — la commande **Explorer un fichier MAT par pages** donne accès aux petites et grandes sources locales. Les structures HDF5 sont consultables. Seule la plage sélectionnée d’une matrice creuse est convertie en matrice dense. Le lecteur ne propose pas de sauvegarde au format creux.
- [Simulation](simulation-057.md) — deux horloges discrètes avec déphasages et signe de retour explicite. Le circuit RLC fournit les énergies stockées, les pertes, le travail de la source et le résidu numérique. La référence [MATLAB](../test/parity/multirate057.m) et le [contrôle NumPy](../test/parity/multirate057.py) sont distincts.
- [Calcul](calcul-057.md) — préparation réutilisable lorsque les deux opérandes changent, FFT de puissances de deux en lecture directe et normalisation des axes non contigus.

## Transport et reprise

Les commandes texte courtes sont encodées directement dans la trame destinée au processus natif. Le journal conserve la chaîne immuable et compte ses octets UTF-8. Les transferts de grandes sources et de données binaires gardent leur chemin existant. Un rapport silencieux déjà décodé peut être réutilisé après comparaison exacte de son JSON, dans la limite de 8 192 octets. Le moteur exécute toujours le calcul d’une source changeante. Le port du worker copie le rapport destiné au client. Les erreurs et les tableaux binaires suivent leurs propres chemins.

Le protocole conserve les 36 opérations existantes. Les mesures instrumentées des deux versions utilisent la trame de temps MFV2 et la croissance de mémoire WebAssembly. Le [banc de comparaison](../.github/workflows/native-pairs.yml) exécute les VSIX issus de deux builds réussis de main, dont la [référence 0.56.0](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/51028188713). Il alterne les deux versions sur la même machine. Chaque scénario du worker comporte 1 000 mesures, sa variante instrumentée 300, et les 60 cas de calcul direct 120 par version. Les répétitions identiques peuvent bénéficier du cache ajouté en 0.56.

## Limites

Le [périmètre compatible](compatibilite.md) reste partiel. La navigation dans certains appels de classes ne fournit pas un moteur général d’objets MATLAB. Les fichiers MEX ne sont pas exécutés. Le bilan énergétique ne couvre pas tous les réseaux Simscape. Les outils de débogage et d’inspection fonctionnent sans installation MATLAB. Le [comparatif documentaire](comparatif-057.md) ne mesure pas les performances de shinyypig.
