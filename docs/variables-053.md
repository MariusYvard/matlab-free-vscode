# Modifier une matrice dans la vue Variables

Dans un dossier de confiance, exécuter `A = reshape(1:240,20,12); B = 99;` puis ouvrir la vue Variables de MATLAB Free. Sélectionner **A**, avancer d’une page de lignes et d’une page de colonnes. La cellule **A(20, 12)** affiche 240. Les indices visibles commencent à 1.

1. Activer la cellule au clavier ou à la souris. Saisir `-3.5e1` puis appuyer sur Entrée ou choisir **Enregistrer**. La valeur devient −35 dans la session.
2. Choisir **Annuler la modification** pour retrouver 240. Avant l’enregistrement, **Échap** ou **Abandonner** ferme le champ sans écrire.
3. Vérifier depuis la console avec `assert(A(20,12)==240); assert(B==99);`. L’exécution d’un script actualise l’explorateur et efface l’historique d’édition.

## Ce qui peut être modifié

L’édition concerne les matrices 2D de classe double, réelles, non vides et entièrement finies, jusqu’à 65 536 cellules. Le champ accepte un nombre décimal fini, avec point décimal et exposant facultatif, sur 64 caractères au maximum. Il n’évalue ni expressions ni appels de fonction. Les matrices complexes et celles qui dépassent ce plafond restent en lecture seule lorsque l’aperçu est disponible.

La modification concerne la session active. Elle ne modifie aucun fichier d’origine. La page affiche au plus 12 lignes et 6 colonnes. La vue ne reçoit que le texte de la fenêtre. L’hôte conserve une copie de la matrice affichée et au plus 20 anciennes valeurs pour cette matrice. Une annulation sur une autre page ramène à la cellule concernée. L’ouverture d’une autre matrice, l’actualisation de la liste, la fermeture de la vue et le rejet d’une écriture invalident cet historique.

## Concurrence et limites

L’hôte contrôle la révision, le nom, les coordonnées de la page, la valeur et la confiance de l’espace de travail. Dans la file de la session, il relit ensuite la matrice et compare ses dimensions et chaque coefficient à l’aperçu avant d’envoyer la matrice entière modifiée via le protocole binaire. L’annulation utilise le même contrôle. Si une autre opération a changé une valeur, même ailleurs dans la matrice, sélectionner **Recharger** puis refaire la modification sur les données actuelles. La comparaison par contenu ne distingue pas deux états redevenus strictement identiques.

## Reproduction

Depuis `extension`, avec le worker compilé, lancer `node --test test/variables053.cjs`. Les contrôles sont aussi chargés depuis `test/data048.cjs`. Ils couvrent les bornes, la saisie, la file d’exécution, les écritures concurrentes, la perte de confiance, le rejet des requêtes périmées et les 20 annulations. La commande `node test/variables-ui.cjs` emploie Playwright et une doublure de l’API VS Code. Définir `MFV_TEST_OUT` vers le dossier `extension/out` du VSIX extrait, et `MFV_CHROMIUM` vers le navigateur de recette si nécessaire. L’essai couvre les deux langues et ne lance pas un hôte VS Code complet.
