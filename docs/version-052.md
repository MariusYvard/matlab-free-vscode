# MATLAB Free 0.52.0 · guide et limites

## Traiter les données d’un capteur

1. Dans un dossier de confiance, ouvrir un grand fichier MAT local pris en charge. [Sélectionner la plage](mat-052.md), saisir un nom libre et lancer l’import. La trame binaire MFI1 demande au moteur de vérifier le nom et les budgets avant de valider la nouvelle variable. Une seconde requête vers le même nom échoue sans remplacer le contenu. La trame MFM1 reste disponible pour les anciennes opérations de remplacement explicite.
2. Essayer les [champs imbriqués et indices](../test/parity/scripts052.m). Le script vérifie aussi les valeurs de la structure d’origine. Les positions commencent à 1 et l’indexation linéaire suit les colonnes.
3. Exécuter [la classe de calibration](../examples/tests/testTypes052.m) depuis le panneau Tests. Elle comporte quatre combinaisons gain et décalage, puis un cas de dérive avec deux tolérances. Voir les [limites des types et des assertions](types-052.md).
4. Dans un autre dossier, ouvrir [le projet de démonstration](../examples/project052/main052.m). Une fonction publique et une fonction privée du même nom doivent donner respectivement 12 et 30. L’import explicite est local au script. Voir [la résolution par appelant](projet-052.md).

## Reprise après interruption

La session interactive conserve les [règles d’arrêt de la 0.51](version-051.md). Quand son historique atteint un multiple de 128 entrées, elle demande au moteur une copie en mémoire de l’espace numérique. Sont admissibles les espaces de 128 variables au maximum et 65 536 éléments denses 2D cumulés. Le moteur écrit un MAT en mémoire puis le relit. Il compare les noms, les dimensions, le caractère logique et les bits des parties réelles et imaginaires. Une différence, une structure, du texte ou un dépassement empêche le remplacement du journal.

Une copie validée devient la première entrée du journal. Après un arrêt, il suffit de la charger et de rejouer les commandes validées depuis cette copie. L’ancienne limite de 512 entrées et 16 Mio continue à s’appliquer aux journaux non compactés. Le journal de secours du processus natif est distinct. En particulier, les limites du processus natif peuvent déclencher le repli portable.

Il n’y a ni sauvegarde sur disque, ni restauration automatique après fermeture de VS Code. L’arrêt du worker ne garantit pas la fin immédiate du processus Rust. Pendant la création ou la restauration d’un point de reprise, une demande d’arrêt ne prend pas effet. Certaines instructions scalaires synchrones restent non interruptibles. Un rejeu d’opérations non déterministes après le dernier point de reprise peut produire des différences.

## Comparaison avec Matlab in VSCode

La [fiche Marketplace de shinyypig](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode) décrit un contrôle du processus MATLAB et une vue des variables utilisant un CSV temporaire. Consultation du 21 décembre 2026. Le [comparatif 0.51](version-051.md#comparaison-orientée-usage) fournit les autres parcours.

| Parcours | Situation documentée chez shinyypig | MATLAB Free 0.52.0 | Suite et difficulté |
|---|---|---|---|
| Importer une plage d’un grand MAT | Commandes du MATLAB installé, interface dédiée non établie | Sélection locale, transfert binaire, protection du nom | Conserver les classes numériques, priorité haute, difficulté forte |
| Reprendre le travail | Bouton d’arrêt pour MATLAB | Points de reprise vérifiés pour certains espaces numériques | Interruption coopérative et persistance, priorité haute, difficulté forte |
| Tester une calibration | Fonctionnalités MATLAB selon installation, intégration au panneau non établie | Paramètres et tolérances dans le panneau Tests | Étendre les fixtures et les types, priorité haute, difficulté moyenne |
| Exécuter des projets existants | Moteur MATLAB, dépend des licences | Résolution privée améliorée et import explicite limité | Classes et imports généraux, priorité haute, difficulté forte |

Ces différences de parcours ne démontrent ni une avance de vitesse sur shinyypig, ni la compatibilité avec tout MATLAB. Les [mesures](performances-052.md) comparent les versions du moteur et un corpus MATLAB distinct. Les nouvelles fonctions ne constituent pas une extension générale des capacités Simulink, Simscape ou des solveurs raides.

## Recette du 21 décembre 2026

| Contrôle | 0.51.0 | 0.52.0 |
|---|---:|---:|
| Tests Rust | 320 | 324 |
| Tests Node par cible native | 145 | 156 |
| Tests portables, hors trois cas natifs | 142 | 153 |
| Panneau Tests de VS Code | 15 | 20 |
| Sorties MATLAB par mode | 383 | 390 |
| Valeurs MATLAB par mode | 89 393 | 91 453 |

- La [première compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50804405622) a échoué sur un diagnostic Clippy du nouveau noyau SVD. Le [build 578217d](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50804642185) passe après adoption de tranches de quatre poids de taille fixe. Les six archives ont été extraites ou vérifiées avec le manifeste et les empreintes des jobs. Les binaires natifs ont été exécutés sur leur plateforme. La [vérification de distribution](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50806621754) a réussi avec publish=false. Aucun envoi Marketplace.
- [MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50804642274) a exécuté cinq nouveaux tests de classe sur le même fichier MATLAB. Les quatre modes de comparaison Linux et les trois rejeux Windows des VSIX portable, natif et automatique passent chacun sur 390 sorties. Les mesures de performance ont un contrôle distinct de 149 800 valeurs.
- Sur Windows, les installations VS Code 1.151.1 en profils isolés des VSIX Windows et portable affichent 20/20 dans le panneau Tests contrôlé par Playwright. Sur copies neuves, les deux modes donnent 42 pour le projet avec import et homonymes, et 42 après arrêt de la boucle FFT et reprise de la matrice. Le renommage privé et l’annulation sur disque ont été contrôlés sur le portable. Le débogueur natif conserve le pas à pas privé, la condition de package et l’espion matriciel. Les interfaces Linux et macOS restent à contrôler sur leurs systèmes.
- Les composants MAT extraits des deux éditions ont été contrôlés avec Playwright et un hôte VS Code simulé sous Edge. La vue Windows utilise une copie du grand fichier MATLAB de la 0.51, la vue portable une copie du fichier régénéré en 0.52. L’import des deux dernières lignes et colonnes lit 68 815 octets. Les quatre valeurs sont conformes dans la session, un deuxième import vers le même nom est refusé et le SHA-256 du fichier reste identique. Un premier essai simulait mal la langue, et une répétition sur un exécutable de développement a signalé un échec d’import sans cause identifiée. Les contrôles finaux sur les éditions livrées vérifient explicitement le résultat dans les deux langues.
- Le [rapport interactif](performances-052.html) a été vérifié sous Edge, y compris les sélecteurs de mesure, les six éditions, les seize références MATLAB, la reprise, les deux téléchargements JSON et la largeur de 390 pixels. Les mesures locales avec worker sont fortement perturbées par la charge.
