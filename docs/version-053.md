# MATLAB Free 0.53.0 · guide et limites

## Reprendre une session numérique

1. Dans un espace local approuvé, exécuter `A=[1+2i 3;4 5]; x=7;`. Choisir **MATLAB: Enregistrer la session numérique** dans la palette. Chaque enregistrement remplace la sauvegarde précédente du même espace. Le fichier MAT est en clair dans le stockage local de l’extension. Il reste sur disque après la fermeture. Pour le retirer, utiliser **MATLAB: Supprimer la session numérique enregistrée** puis confirmer.
2. Ouvrir à nouveau le même espace dans une session vide. Choisir **MATLAB: Restaurer la session numérique**, puis exécuter `disp(x+imag(A(1)))`. Le résultat attendu est **9**. Une session contenant déjà des variables refuse la restauration.
3. Les commandes acceptent uniquement les variables numériques que le moteur relit à l’identique, au plus 128 variables et 65 536 coefficients. Les types non pris en charge font échouer la sauvegarde entière. Le moteur vérifie une copie avant remplacement. La vérification de format ne garantit pas l’authenticité d’un fichier. Les graphiques, les scripts, les points d’arrêt et la pile d’annulation ne sont pas sauvegardés. La reprise automatique [après interruption](version-052.md) reste distincte. L’arrêt peut encore nécessiter la reconstruction du worker.

## Du projet au modèle

- [F12 et imports génériques](projet-053.md) et [projet minimal](../examples/project053/main053.m). Les deux packages ont des fonctions homonymes. Un import explicite peut lever l’ambiguïté.
- [Tableaux de chaînes](types-053.md). Le nouveau type peut nécessiter un changement des anciens scripts qui traitaient des guillemets doubles comme des apostrophes. Les objets string ne sont pas exportés tels quels en MAT.
- [Édition avec annulation](variables-053.md). Le fichier source reste intact. L’annulation porte sur la matrice sélectionnée.
- [Deux systèmes à deux entrées et deux sorties](../test/parity/loops053.m). `series(P,Q)` applique Q à la sortie de P, à période commune et dans la limite de 16 états. `feedback(P,K)` ferme une boucle négative par un gain réel statique. Le signe positif est disponible en troisième argument. Le moteur résout le couplage direct et rejette une boucle singulière. Les réseaux arbitraires de contrôleurs, les classes MATLAB générales et un solveur Simscape complet restent hors périmètre.

## Démonstration de deux circuits RC couplés

Chaque nœud a une capacité de 1 F et une conductance de fuite de 1 S vers la masse. Une conductance de 2 S relie les deux nœuds. La matrice de retour transforme la différence de potentiel en deux courants opposés.

```matlab
plantRC = ss(-eye(2),eye(2),eye(2),zeros(2));
coupledRC = feedback(plantRC,[2 -2;-2 2]);
gainRC = dcgain(coupledRC);
sampleRC = c2d(coupledRC,0.2,'zoh');
[AdRC,BdRC,CdRC,DdRC] = ssdata(sampleRC);
sumRC = AdRC*[1;1];
diffRC = AdRC*[1;-1];
voltageRC = gainRC*[1;0];
```

Sous une injection constante de 1 A au premier nœud, les tensions stationnaires valent 0,6 V et 0,4 V. Avec les entrées nulles, les modes commun et différentiel décroissent respectivement comme exp(−t) et exp(−5t). Pour un pas de 0,2 s, le [contrôle indépendant](controle-053.md) vérifie les deux vecteurs et les tensions à 10⁻¹² près. Cette démonstration suppose un modèle d’état linéaire déjà établi. La génération automatique des équations à partir d’un réseau physique reste à développer.

## Comparaison avec shinyypig

Relevé documentaire du 21 décembre 2026 sur la [fiche publique](https://marketplace.visualstudio.com/items?itemName=shinyypig.matlab-in-vscode), en complément du [comparatif des extensions](comparatif-050.md). Aucune mesure chronométrée du concurrent. Une fonction absente de la fiche reste à vérifier dans le produit.

| Usage | shinyypig selon sa fiche | MATLAB Free 0.53 | Prochain écart à traiter | Difficulté · priorité |
|---|---|---|---|---|
| Exécuter un projet | Terminal MATLAB, backend Python conseillé sous Windows | Moteur autonome, sections et ligne suivante. Compatibilité MATLAB partielle | Classes et projets dépendant de toolboxes | Élevée · P1 |
| Explorer les variables | Webview et fichier CSV temporaire dans le dossier courant | Transfert binaire local, page de 12 × 6, édition et annulation bornées sans CSV dans le projet | Grands tableaux et séries de modifications | Moyenne · P1 |
| Interrompre, reprendre | Arrêt du processus, accès au workspace MATLAB | Interruption, reprise sur journal borné, nouvelle sauvegarde numérique volontaire | Interruption coopérative et autres types | Élevée · P1 |
| Navigation et documentation | Documentation MATLAB et ouverture dans son éditeur | F12, complétion sur imports génériques, débogueur intégré partiel | Suivi des fonctions imbriquées et des classes | Élevée · P1 |
| Portée scientifique | Opérations disponibles dans le MATLAB installé | Sous-ensemble indépendant, gain statique et cascade MIMO, [mesures](performances-053.md) | Retours dynamiques et validation de modèles plus larges | Élevée · P2 |

## Vérifications du commit 978ca7c

[Compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50812786164) · [Parité MATLAB R2025b Update 7](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50812786040) · [Contrôle Marketplace sans envoi](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/50814543178)

| Contrôle | 0.52.0 | 0.53.0 |
|---|---:|---:|
| Tests Rust réussis | 324 | 330 |
| Tests Node sur chaque cible native | 156 | 165 |
| Tests Node portables, hors 3 réservés au natif | 153 | 162 |
| Tests affichés dans les deux profils VS Code Windows | 20/20 | 20/20 |
| Sorties conformes par configuration | 390 | 398 |
| Valeurs par configuration | 91 453 | 91 511 |
| Valeurs contrôlées dans le banc de performances MATLAB | 149 800 | 149 800 |

Les quatre comparaisons Linux (Rust, worker portable, natif et automatique) et les trois relectures sous Windows (portable, natif et automatique) passent sur les mêmes données MATLAB. Sous Windows natif, les quatre nouvelles sorties MIMO sont conformes avec un écart absolu maximal de 5,56 × 10⁻¹⁷ au plus. Les quatre sorties sur les chaînes ont un écart nul. La comparaison porte sur les dimensions et les valeurs numériques du [script de référence](../test/parity/scripts053.m), sans sérialisation des objets string.

Sur chacun des deux VSIX Windows, le [contrôle indépendant](controle-053.md) vérifie 10 376 composantes de FFT et transformées inverses (écart maximal 2,51 × 10⁻¹² au plus), 24 192 coefficients de produits matriciels exacts et les six valeurs du circuit couplé. Les 52 tests complémentaires de navigation, de données et de gestion des tests passent par moteur. Une tentative préparatoire avec une ancienne sortie de compilation dans un dossier de travail a échoué. Les résultats retenus ont été reproduits sur les binaires extraits et vérifiés.

Deux profils isolés de VS Code sous Windows ont exécuté le projet avec import générique (45), sauvegardé la session, redémarré le moteur et retrouvé le calcul attendu (50). La tentative de restauration dans une session modifiée a conservé la valeur 11. L’arrêt et la reprise, la résolution privée, le débogueur natif et le renommage multifichier suivi de son annulation sur disque passent aussi. Les dix hôtes d’extension ont quitté avec le code 0. À la fermeture de certains profils, le processus AgentHost de VS Code a journalisé des erreurs de libération des ressources après la sortie de l’hôte d’extension. L’installation graphique sur Linux et macOS reste à vérifier.

Playwright a contrôlé le panneau Tests dans VS Code. Les tests de composants sur Edge isolé, avec API de l’éditeur simulée et vrais workers, couvrent en français et anglais la pagination, la modification, l’annulation et les conflits de saisie. L’import en bas à droite du fichier v7.3 non compressé de 33 653 438 octets généré par MATLAB lit 68 815 octets pour la fenêtre de 2 × 2, refuse l’écrasement et laisse le SHA-256 du fichier intact. Ce test n’étend pas les dispositions HDF5 acceptées.
