# Moteur Rust de MATLAB Free

## Valeurs singulières et réutilisation en 0.45.0

### Décomposition en blocs

Pour une matrice carrée A de 16 à 256 lignes, [independent_blocks](../core/src/linalg.rs) cherche les séparations contiguës exactes. Tout coefficient non nul (i, j), même imaginaire ou très petit, interdit les coupures de min(i, j) à max(i, j) exclu. Le parcours des intervalles maintient la plus grande extrémité rencontrée. Quand aucune liaison ne dépasse l’indice courant, le bloc se termine. Un coefficient non nul dans un coin hors diagonale suffit à exclure immédiatement toute séparation.

Les valeurs singulières de la somme directe sont la réunion des spectres des blocs, multiplicités comprises. Chaque bloc conserve sa propre échelle, puis un tri décroissant global précède les calculs de rang et de conditionnement. La détection coûte au plus un balayage quadratique et un tableau de 256 indices. Elle ne permute pas les inconnues, ne néglige aucun couplage et ne modifie pas les demandes de vecteurs singuliers. Les matrices rectangulaires conservent le chemin antérieur.

Le [banc de contrôle](bench-spectrum-045.cjs) pondère les colonnes d’une base orthonormée en cosinus. Les poids positifs donnent le spectre exact. Ce cas distingue une, deux et huit composantes sans dépendre d’une seconde implémentation de la SVD. Les [tests du moteur](../core/src/linalg.rs) vérifient en plus les modifications hors diagonale, deux échelles très éloignées, les entrées complexes et non finies.

### Durée de vie des données

Dans [RustSession](../extension/src/RustSession.ts), une commande courte, silencieuse et terminée par un point-virgule peut réutiliser sa dernière réponse JSON. Rust exécute la première requête. À la répétition exacte, la session vérifie que les affectations ne lisent que des noms déjà définis dans ce même texte et que les appels appartiennent à une liste de fonctions numériques non masquées. Les réglages scalaires littéraux restent admissibles. Limites de 512 caractères de source et de 8 192 caractères pour la réponse du worker. La session ne conserve qu’une réponse et en donne une copie indépendante à chaque appel.

Les lectures de matrice et la sauvegarde MAT préservent cette réponse. Toute autre opération différente l’invalide, comme la perte du worker. Les dépendances externes, mises à jour indexées, commentaires, scripts non silencieux et modifications de paramètres repassent par le moteur. La session mémorise aussi le dernier texte refusé. Lorsqu’il revient, Rust exécute la commande sans que TypeScript réexamine son admissibilité. Ce refus peut occasionner un calcul supplémentaire si le contexte a changé. Il ne permet jamais de réutiliser un résultat. La commande `clear` efface aussi ce texte. Les [tests de session](../extension/test/core.test.cjs) contrôlent le nombre de messages, les écritures et les copies. Le banc du worker appelle directement le moteur sans cette réutilisation de la réponse par l’hôte.

Le [cache Rust](../core/src/cache.rs) partage le résultat de la division d’un axe par un scalaire, par exemple pour tracer simultanément le sinus et le cosinus du même temps réduit. Il vérifie l’identité du tampon vivant, sa forme, son type et les bits du diviseur. Il conserve au plus un axe de capacité 65 536 coefficients et son résultat. Les caches de sinus et de cosinus acceptent aussi les surfaces dans cette limite. Trois échantillons conditionnent l’admission, puis le moteur exige le même tampon ou l’égalité exacte de tous les éléments. Une écriture détache le tampon partagé.

## Résolutions et sessions en 0.44.0

### Plusieurs seconds membres pour la même matrice

Dans `A\B`, la recherche des pivots et l’élimination sur A ne dépendent pas de B. Le [moteur matriciel](../core/src/matrix.rs) conserve le triangle supérieur, les multiplicateurs d’élimination et l’ordre des échanges. Pour chaque colonne de B, il rejoue chaque permutation immédiatement avant son étape d’élimination. La substitution arrière suit l’ordre antérieur. Ce choix évite de permuter rétroactivement les multiplicateurs des colonnes précédentes.

Le [cache de session](../core/src/cache.rs) examine d’abord le résultat complet mémorisé. Si B a changé, une seule factorisation peut être réutilisée. La matrice doit être carrée, de 16 à 256 lignes, de capacité au plus 65 536 coefficients, avec une somme des tailles des entrées et de la sortie au plus égale à 196 608 coefficients. La forme, le type logique et les bits de chaque partie réelle et imaginaire doivent correspondre, ou le tampon doit être partagé à forme et type identiques. Une factorisation singulière échoue avant de remplacer la précédente. Les matrices plus grandes conservent le chemin de résolution ordinaire dans ses limites de taille.

Cette optimisation interne reprend le principe de séparation entre factorisation et résolution décrit dans [LAPACK DGETRS](https://www.netlib.org/lapack/explore-html/d6/d49/dgetrs_8f_source.html). Le moteur n’expose pas encore les objets [decomposition](https://www.mathworks.com/help/matlab/ref/decomposition.html) de MATLAB. Le calcul est implémenté dans le dépôt sans nouvelle dépendance.

### Valeurs singulières réelles

La [réduction de Householder et les rotations QR](../core/src/linalg/real.rs) déjà utilisées en natif s’appliquent aussi en WebAssembly pour les valeurs seules des matrices réelles de 12 à 256 lignes et colonnes. Les diagonales exactes gardent leur traitement direct. Le [calcul général](../core/src/linalg.rs) reprend les données intactes pour les cas mal conditionnés, une dérive d’énergie ou un échec de convergence. Les facteurs complets et les matrices complexes gardent leur traitement spécifique. Les seuils de repli sont détaillés dans le [guide SVD](svd-036.md).

Le [banc du cache](bench-svd-cache.cjs) compare les empreintes des sauvegardes MAT. Si les arrondis diffèrent en WebAssembly, il contrôle chaque valeur singulière avec une tolérance de 10⁻¹¹ × (1 + |référence|). Il remplace ensuite les deux spectres par le même vecteur nul et exige des sauvegardes identiques pour toutes les autres variables. Cette étape a lieu hors chronométrage. Chaque script recalcule entièrement son spectre.

### Première commande matricielle

La [session](../extension/src/RustSession.ts) conserve au plus une instance locale pour les expressions scalaires. Avant de la réutiliser, elle fait exécuter `clear` par Rust. Quand une commande nécessite le [worker](../extension/src/worker.ts), le port transporte ensemble la commande et un instantané MAT des variables. Le worker importe les variables puis traite la commande. Si l’import échoue, l’hôte reste propriétaire des scalaires. Si seule la commande échoue, le worker conserve l’état importé. Le mode natif forcé avec binaire ne passe pas par cette instance locale.

Le [test d’intégration](../extension/test/core.test.cjs) compte les messages, injecte un instantané invalide puis vérifie la reprise, les transferts binaires et les effacements successifs. Le [banc de transition](bench-handoff-044.cjs) distingue le coût total, la première matrice et la commande suivante. Le premier usage peut encore nécessiter la compilation du module ou le démarrage du worker. La session réutilise ensuite sa mémoire jusqu’à sa fermeture.

## Calculs répétés et transferts en 0.43.0

### Décomposition et préparation des entrées

Le [script de SVD répétée](../test/perf/singular.m) reconstruit sa matrice avant la décomposition. Le [cache Rust](../core/src/cache.rs) retient désormais le dernier produit `.*` de matrices de même taille lorsque les deux tampons sont partagés, contiennent de 256 à 65 536 coefficients et ont une capacité d’au plus 65 536 coefficients chacun. Une réutilisation exige les deux mêmes allocations, les mêmes dimensions et les mêmes attributs logiques. La conservation des deux entrées empêche la réutilisation de leur adresse par une allocation ultérieure.

Les alias d’un [tableau dense](../core/src/matrix/buffer.rs) partagent également le résultat du test de présence de valeurs complexes. Une écriture invalide ce résultat sur le tampon modifié. La copie à la première écriture protège les instantanés. Cette optimisation porte sur la préparation de la SVD. Le [test à entrée variable](../test/perf/varysvd.m) exerce séparément la décomposition.

### Commandes courtes

Au début d’une session ou après un `clear` isolé, [RustSession](../extension/src/RustSession.ts) peut appeler le moteur WebAssembly dans le processus hôte. Le module compilé est partagé et chaque session a sa propre instance. Ce chemin est disponible en automatique et en portable. Avec le natif forcé et le binaire présent, la session utilise le worker.

Le [filtre](../extension/src/ScalarSession.ts) accepte au plus 192 caractères ASCII, six segments séparés par des points-virgules, segment terminal vide compris, et 16 noms. Il reconnaît les affectations et `disp` sur des nombres décimaux et des variables connues, avec les opérateurs arithmétiques simples. Rust conserve l’analyse et l’évaluation. La lecture d’une variable et la sauvegarde restent locales. À la première opération qui nécessite le worker, la session envoie un instantané MAT et le conserve jusqu’à l’accusé de réception de l’import. Les opérations suivantes restent sur le worker jusqu’à effacement. Ce passage a un coût, à distinguer du temps d’une commande scalaire à chaud.

### Figures

Pour les positions en double précision, le [producteur MFP1](../core/src/plot_frame.rs) copie les octets contigus sur les cibles petit-boutistes avec `bytemuck`. La conversion explicite reste disponible sur les autres cibles. La [compression des attributs WebGL](gpu-043.md) intervient ensuite dans le panneau. Le compteur WebGL ne mesure donc ni la taille de MFP1 ni la consommation totale de la carte graphique.

## Latence des commandes et solveurs en 0.42.0

Le [tampon matriciel](../core/src/matrix/buffer.rs) conserve une valeur réelle ou complexe directement dans la matrice. Une opération qui agrandit ce tampon le convertit en tableau. Les tableaux denses gardent le partage avec copie à la première écriture. Les calculs entre scalaires évitent la création d’un tableau intermédiaire et réutilisent les opérations complexes du moteur.

Lors de la négociation avec le [worker](../extension/src/worker.ts), `compactSequence` autorise un envoi unique de sections courtes. Pour les sources de 127 octets UTF-8 au plus, les quatre caractères de longueur sont encodés sur quatre octets et restent compatibles avec la trame à longueur non signée en petit-boutiste. Les autres séquences conservent le chemin binaire. Les limites restent de 32 sections et 1 Mio. Les réponses JSON courtes évitent une conversion intermédiaire. Les résultats volumineux empruntent le chemin structuré. Les appels restent ordonnés et partagent la session, y compris après un échec.

Les [solveurs denses](matlab-042.md) traitent plusieurs seconds membres. Pour les [systèmes physiques linéaires](physique-042.md), TR-BDF2 conserve jusqu’à seize factorisations LU dans une simulation. La réutilisation exige une matrice constante et un pas compatible. Les lois non linéaires de conduction restent évaluées en fonction de la température.

Les [mesures de petits calculs](bench-small-042.cjs) font varier les entrées, comparent les réponses des sections et vérifient l’état final de la session. Le [banc des solveurs](bench-forced-042.cjs) vérifie les trajectoires avant de comparer les durées.

### Correction de la résolution dense

L’opérateur de division à gauche sur une matrice carrée emploie une élimination avec pivot partiel. La [première série](benchmark-0.42.0-control.json) a montré une régression sur le [système de 48 équations](../test/perf/solve.m). Le [correctif](https://github.com/MariusYvard/matlab-free-vscode/commit/70616e52b40b042c9d4fd389f693dee2e26b9236) obtient deux tranches mutables avant la boucle de pivotement. Une éventuelle copie liée au partage des variables se fait à cet instant. La colonne sous le pivot reçoit les multiplicateurs. Le moteur met ensuite à jour les colonnes restantes et chaque second membre dans leur ordre de stockage. Les colonnes déjà éliminées ne participent plus aux permutations. La remontée lit uniquement le triangle supérieur.

Un test à cinq seconds membres contrôle les pivots complexes, la solution et la conservation des deux opérandes partagés. La recherche par contenu dans le cache SVD emprunte aussi les tranches hors de la boucle, sans modifier la comparaison bit à bit ni la politique d’éviction.

Le moteur est une implémentation indépendante de calcul matriciel. Le même code Rust s'exécute dans le binaire `mfv-core` et dans le module WebAssembly du VSIX. Le module reçoit du texte ou des octets et renvoie des données. Dans VS Code, les calculs sont sérialisés dans un worker Node. Toutes les commandes d'exécution partagent une session Rust.

## Version 0.41.0

### Coût d’une sélection

Dans [RustSession](../extension/src/RustSession.ts), une affectation numérique terminée par un point-virgule peut contenir des opérations arithmétiques sans lecture de variable. Après exécution réussie et silencieuse, la répétition immédiate du même texte et de la même opération peut réutiliser la réponse. Limites de 512 caractères de source et 8 192 caractères de JSON. Chaque appel reconstruit sa propre réponse. Un autre appel, une erreur du worker ou la fermeture de session invalide ce raccourci. Les appels de fonctions, lectures et incréments restent exécutés.

Le [pont WebAssembly](../extension/src/Core.ts) écrit les textes de 4 096 unités UTF-16 au plus en UTF-8 directement dans la zone réservée. La vue est créée après la réservation puisque la mémoire peut croître. Le message entre le thread de VS Code et le worker existe toujours. Le lexer Rust réserve au plus 64 emplacements initiaux.

### Grilles et calculs répétés

Le [cache de session](../core/src/cache.rs) reconnaît deux intervalles réguliers de 256 à 65 536 éléments. Il mémorise d’abord une clé formée des bits du début et du pas et de la longueur validée. À la deuxième demande, il conserve la matrice. Une écriture ultérieure détache ses données. Les deux grilles peuvent retenir ensemble 2 Mio de valeurs complexes. Les opérations suivantes peuvent reconnaître un tampon identique sans parcourir le vecteur. Les entrées variables peuvent au contraire payer une copie si elles modifient une grille partagée.

### Décision du moteur

En automatique, le [worker](../extension/src/worker.ts) garde le moteur de l’espace de travail après une première écriture réussie. Un `clear` complet libère ce choix et supprime les variables. Les simulations indépendantes peuvent utiliser un autre moteur. Les modes forcés restent disponibles.

Les indications de taille sont lexicales, limitées à des constructeurs tels que `eye` et `reshape`. Hors Windows, des dimensions explicites jusqu’à 64 favorisent WebAssembly pour les produits et puissances. Sous Windows le seuil natif préexistant est 192 sur la première dimension reconnue. Pour les décompositions dont `svd`, une petite construction explicite jusqu’à 16 peut éviter le démarrage natif. Sous Linux x64, une FFT écrite directement sur une plage entière de 256 éléments au plus, sans longueur supplémentaire, ne force plus ce démarrage. Les autres indices intensifs, par exemple un système linéaire, restent prioritaires. Ces seuils sont des heuristiques, sans évaluation du programme ni garantie sur la dimension effective. [Test sur les paquets extraits](../extension/test/package-smoke.cjs).

### Autres modules

Les [angles et conversions](../core/src/matrix/angles.rs) utilisent les coordonnées cartésiennes, polaires et sphériques. Voir les [limites numériques](compatibilite.md), les [modèles de simulation](physique-041.md) et le [rendu 3D](gpu-041.md).

## Version 0.40.0

Le formatage du texte et la projection des figures restent dans l’extension TypeScript. Le [formateur](formatage.md) n’exécute pas de script et n’ouvre pas de session Rust. Le filtrage visuel conserve les données en mémoire pour permettre un autre cadrage.

Le [module de calcul différentiel](../core/src/signal/calculus.rs) est commun aux deux moteurs. `gradient` prend des différences sur les axes du tableau, avec des espacements scalaires ou des coordonnées. Les polynômes sont fournis par puissances décroissantes. Pour deux entrées et deux sorties, `polyder` applique la règle du quotient. Les références [gradient](https://www.mathworks.com/help/matlab/ref/gradient.html), [polyder](https://www.mathworks.com/help/matlab/ref/polyder.html) et [polyint](https://www.mathworks.com/help/matlab/ref/polyint.html) définissent les conventions visées.

Le calcul des [modèles de trigonométrie et de conduction](physique-040.md) passe par les graphes de simulation existants. La paroi cylindrique utilise le logarithme du rapport des rayons. La conduction plane utilise la surface et l’épaisseur. Les autres hypothèses des profils thermiques restent applicables.

## Version 0.39.0

### Appels courts et état de session

[RustSession](../extension/src/RustSession.ts) signale au worker qu’il accepte des messages texte préfixés pour les opérations `run`, `projectSource` et `chartSource` jusqu’à 4 096 unités UTF-16. Les autres messages conservent le protocole précédent. Les grandes figures utilisent toujours leurs colonnes binaires. Il n’y a pas de mémoire partagée entre l’hôte et le processus natif.

Seule une répétition consécutive de la même opération et du même texte peut éviter l’aller-retour. Le texte doit tenir en 512 unités et ne contenir que des affectations de nombres littéraux terminées par un point-virgule. La réponse réussie doit être silencieuse, sans tracé et tenir en 8 192 unités. Chaque lecture reconstruit un objet à partir du JSON conservé. Une autre demande, la perte du worker ou la fermeture de la session invalide ce résultat. Les calculs dépendant du contenu de variables restent exécutés. Le [cache SVD](svd-039.md) est distinct et appartient au moteur.

### Figures et simulation

Le canevas tient compte de la densité de l’écran dès 1×. Cette décision réduit le suréchantillonnage sur les écrans de faible densité et peut modifier l’anticrénelage. La projection des courbes denses utilise des tableaux typés. Sur les traits continus, la simplification est locale et borne la distance projetée à 0,18 pixel physique. Les sondes gardent les points d’origine et les pointillés conservent leur chemin complet. Le rendu des surfaces réutilise les faces et leur ordre de profondeur.

Pour les [systèmes raides](solveur-raide.md) linéaires admissibles, TR-BDF2 réutilise une même factorisation aux deux étapes implicites et contrôle les résidus. Les factorisations restent locales à une simulation. La voie de Newton reste disponible pour les graphes non linéaires. Le [profil thermique à deux masses](joule-boitier.md) reste expérimental.

## Version 0.38.0

### Fichiers de fonctions

L’interpréteur conserve les limites entre fichiers pendant la résolution des dépendances. Une [fonction](https://www.mathworks.com/help/matlab/ref/function.html) externe unique peut se terminer à la fin de son fichier après fermeture de ses boucles et conditions. Les méthodes, fonctions locales d’un script et définitions multiples exigent encore leurs délimiteurs explicites. La constante [eps](https://www.mathworks.com/help/matlab/ref/eps.html) correspond à l’écart entre 1 et le double immédiatement supérieur. Les variantes paramétrées sont hors périmètre. [assert](https://www.mathworks.com/help/matlab/ref/assert.html) accepte une condition logique scalaire et éventuellement un message, précédé ou non d’un identifiant. Une assertion fausse annule les affectations du script. Le formatage à arguments variables est absent.

Le [contrôle externe](../test/coupled-project.cjs) vérifie les empreintes des fichiers amont de [Spatial Math](https://github.com/petercorke/spatialmath-matlab) avant d’essayer cinq fonctions. Le code tiers reste hors du paquet. Depuis la racine du dépôt, exécuter `node test/coupled-project.cjs chemin/extension/out/worker.js chemin/spatialmath-matlab coupled.json` avec une édition native de la plateforme. Le rapport sépare les erreurs de chaque fonction et les neuf traces électrothermiques. Exécuter ensuite `python test/coupled-heat.py coupled.json` pour comparer les deux moteurs à SciPy.

### Trajet des figures

Les scripts stockent les coordonnées denses des courbes et des grilles dans des vecteurs de doubles rattachés à leur figure. Un remplacement de sous-figure supprime ses anciennes colonnes. Les légendes et le style restent dans les métadonnées. Les sorties JSON sérialisent les vecteurs en tableaux à la demande. Les commandes MFP1 déplacent les colonnes vers l’encodeur, avec le même ordre de champs et le même alignement. Les figures FIG, les intervalles et les diagrammes de contrôle passent par le convertisseur de tableaux existant.

La session de la visionneuse demande explicitement la séparation des trames. En WebAssembly, [Core.ts](../extension/src/Core.ts) lit l’en-tête dans la mémoire du module et copie uniquement les octets des séries dans un ArrayBuffer dédié. Le worker transfère ce tampon à l’hôte. [PlotFrame.ts](../extension/src/PlotFrame.ts) réutilise le même tampon pour le panneau et ne développe les tableaux JavaScript de l’API que si le rapport les demande. Le texte et la liste des variables restent hors du tampon transmis au panneau. Le protocole natif conserve sa trame complète. Aucune mémoire WebAssembly partagée entre les sessions.

La [sonde](bench-figures-038.cjs) associe chaque VSIX à son propre adaptateur TypeScript. Elle compare les métadonnées et tous les octets des quatre scènes après chaque appel, dont une trajectoire modifiée à chaque passage. Le chronomètre inclut le calcul et la préparation de la réponse par l’hôte. Le transfert à VS Code et le dessin ont leurs propres sondes.

### Calcul et simulation

Le [cache des spectres](svd-038.md) garde au plus 32 entrées et 131 584 coefficients complexes réservés. Le [banc SVD](bench-svd-cache.cjs) couvre les cycles de 1, 2, 4, 5, 8, 16 et 32 matrices et une écriture indexée. Le [banc RK4](bench-rk4.cjs) contrôle la réponse analytique et les trames de six simulations, dont une [boucle à deux intégrateurs](asservissement.md). Le [profil à effet Joule](joule-mixte.md) traite des échanges thermiques non linéaires indépendamment du chemin rapide RK4.

## Version 0.37.0

### Sessions et petits calculs

Chaque session sérialise ses appels et garde ses écouteurs pendant la durée de vie du worker. Un seul calcul peut être en attente par session. Les messages tardifs d’un ancien worker sont ignorés. Après une erreur de script, la session reste ouverte et les affectations incomplètes sont annulées.

L’option interne `scriptText` permet au worker de transmettre directement le JSON déjà produit par Rust pour les réponses complètes de 64 Kio au maximum. L’hôte le décode une fois. Le worker continue à lire les demandes de résolution de fonctions et à gérer le journal de récupération. Le protocole objet reste disponible par défaut pour les consommateurs historiques. Les figures et les matrices binaires gardent leur format.

### Affichage

Une courbe 3D continue de plus de 512 points est tracée par groupes de 128 segments. Les extrémités rondes se rejoignent sur un point commun. Les tirets et pointillés gardent une trajectoire unique pour préserver leur phase. L’anticrénelage aux raccords peut différer. Le tableau de projection est réutilisé après rotation ou changement de zoom, sans décimation des points inspectables. La première notification de redimensionnement évite un second dessin si les dimensions et la densité de pixels sont inchangées.

La [sonde Playwright](../extension/test/render.cjs) réutilise le même panneau, avec les données déjà disponibles dans Chromium. Les temps de traitement du message et de deux rappels d’affichage incluent des coûts différents. Le [banc de comparaison](bench-037.cjs) emploie la couche TypeScript de chaque version pour les appels de session, et le même protocole MFP1 pour les deux versions de la visionneuse.

### Calcul et simulation

Voir le [cache SVD et les normes](svd-037.md), le [moteur CC et le solveur](moteur-charge.md) et les [échanges radiatifs](rayonnement.md). Les mesures isolées sont reproductibles avec [le banc SVD](bench-svd-cache.cjs) et [le banc RK4](bench-rk4.cjs).

## Version 0.36.0

### Transport des figures MFP1

Les opérations 32, 33 et 34 couvrent respectivement le script courant, le projet avec ses fonctions résolues et le fichier FIG. Le moteur conserve les opérations historiques. Une demande de dépendance manquante ou un calcul sans figure produit toujours une réponse JSON. Les scripts engagent les variables de session dans les mêmes conditions que les commandes précédentes.

Pour les figures, [Rust](../core/src/plot_frame.rs) écrit les quatre octets ASCII `MFP1`, la longueur du JSON en entier non signé de 32 bits petit-boutiste, puis le JSON UTF-8. Chaque série numérique y est remplacée par sa longueur. Après alignement sur huit octets, les doubles petit-boutistes suivent dans l’ordre des figures. Les champs présents se succèdent dans l’ordre `x y z u v theta radius omega edges`, puis `intervals.lower` et `intervals.upper`. Les étiquettes, indices de sous-figures et styles restent dans les métadonnées.

Le worker transmet le tampon dédié par transfert de propriété. [Le décodeur](../extension/src/PlotFrame.ts) isole les octets numériques pour la page, qui ne reçoit ni les variables ni les messages de la console. L’hôte ne matérialise les tableaux classiques de la commande qu’à la lecture de `plots`. La séquence transactionnelle conserve son protocole puis regroupe ses figures en un seul tampon pour la webview.

La webview signale sa disponibilité à l’ouverture ou après recréation. Le panneau retient la dernière version, ignore les messages périmés et déconnecte les observateurs lors du remplacement du contenu. Les tableaux de coordonnées sont des vues `Float64Array`. La page construit les chemins SVG et les scènes 3D localement. La majeure partie du travail de rendu et de projection reste à la charge de la page. Les opérations de lecture du processus natif, de la mémoire WebAssembly et d’isolation des données peuvent effectuer des copies.

Les applications intégrées qui génèrent leur propre HTML conservent le chemin de compatibilité. La première commande au worker n’attend plus une requête de diagnostic préalable. Le démarrage et le calcul ont des délais distincts.

### Calcul et modèles

[Normes et valeurs singulières](svd-036.md) décrit le calcul natif et ses conditions de repli. La préparation des entrées FFT emploie des boucles spécialisées pour translater et multiplier des vecteurs par un scalaire. La division réelle par un nombre quelconque conserve la division IEEE, sans remplacement par un inverse approché. Les [tables de calibration](etalonnage.md) et la [convection](convection.md) précisent les profils supplémentaires.

## Ajouts de la 0.35.0

### De la simulation à l’oscilloscope

La réponse `MFT1` contient un en-tête de 16 octets, les métadonnées JSON alignées sur huit octets, le temps et une colonne de doubles par trace. Le worker transfère la réponse à l’hôte. `RustSession.traceFrame` isole les octets utiles si le tampon contient d’autres données. L’éditeur et la visionneuse transmettent cet `ArrayBuffer` par `postMessage`. Le [décodeur commun](../extension/src/Binary.ts) contrôle la structure et fournit des vues `Float64Array` à l’oscilloscope. La réception des anciens tableaux reste possible.

L’hôte conserve la dernière trame de la visionneuse pour une importation explicite. La webview demande l’import, sans fournir les valeurs. L’opération 31 lit les doubles dans Rust. Les contrôles de nom, de regroupement, de décimation et de collision sont communs avec la voie JSON. L’écriture reste transactionnelle et s’inscrit dans le journal borné de reprise native. Les figures MATLAB ordinaires conservent leur chemin existant.

La [sonde VS Code](../extension/test/webview-roundtrip.cjs) utilise le panneau d’une extension de test qui déclare une version récente de VS Code. L’[API Webview](https://code.visualstudio.com/api/references/vscode-api#Webview) prend en charge les tampons binaires. Des copies restent possibles entre processus et au passage du module WebAssembly. Aucune mémoire partagée générale n’est nécessaire.

### FFT et algèbre linéaire

Le chemin SIMD WebAssembly prépare deux arguments réels à la fois sur les grilles admissibles de sinus et de cosinus. Les cas non couverts reprennent le calcul scalaire. Pour au moins 32 éléments, la division par une puissance de deux réelle normale utilise son inverse exact. Les autres diviseurs conservent la division. Le test [FFT sur entrées variables](fft-034.cjs) distingue la création du signal, la mise à jour d’un point et les appels identiques.

Le moteur conserve un spectre dense par session quand la plus petite dimension atteint huit. La forme et la nature logique doivent correspondre. Les données doivent partager le même stockage ou présenter les mêmes bits. Une écriture indexée ou un changement de forme force donc une nouvelle vérification. La [SVD](svd-035.md) reconnaît les diagonales exactes et distingue valeurs seules et facteurs. Les scripts [varysvd](../test/perf/varysvd.m) et [rankpair](../test/perf/rankpair.m) séparent une décomposition nouvelle d’une réutilisation dans le même script.

Les [tables d’étalonnage](etalonnage.md) et le [bilan de rotation](bilan-rotation.md) documentent les conventions, exemples et restrictions de simulation.

## Ajouts de la 0.34.0

### Échanger une matrice depuis une autre extension

```js
const api = await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
const session = api.createSession()
try {
    await session.setMatrix('A', 2, 2, new Float64Array([1, 2, 3, 4]))
    await session.evaluate('B = 2*A;')
    const {rows, cols, real, imag} = await session.getMatrix('B')
    // real contient [2, 4, 6, 8] dans l’ordre des colonnes. imag est absent ici.
} finally {
    session.dispose()
}
```

`setMatrix(nom, lignes, colonnes, réel, imaginaire?)` accepte des plans Float64Array de même longueur. La copie immédiate laisse au client la propriété de ses tableaux. Un échec conserve l’espace précédent. Le moteur journalise les écritures natives validées pour la reprise en WebAssembly. `getMatrix` renvoie un instantané modifiable sans incidence sur la session. Si les parties imaginaires sont toutes nulles, seul le plan réel est renvoyé. Noms ASCII de 1 à 63 caractères, matrice dense double de 1 à 1 000 000 éléments et limites usuelles de la session.

`session.simulateTraces(system, durée, pas, entrée = 1)` prend par exemple le premier élément de `(await api.readDiagram(octets)).systems`. Les vues `time` et `traces[i].values` partagent le même tampon de réponse. Le détachement de ce tampon invalide toutes ces vues. Les commandes historiques et `api.simulate` conservent leurs tableaux JavaScript. L’analyse d’un modèle et une simulation autonome ne changent aucune variable du client.

### Transport

Le [code Rust](../core/src/binary.rs) et le [décodeur](../extension/src/Binary.ts) utilisent l’ordre petit-boutiste. Les opérations existantes 14 et 24 restent disponibles en JSON. Le client et le moteur sont distribués ensemble.

| Opération | Trame |
|---|---|
| 27 et 28 | Simulation et projet. En réponse, signature ASCII MFT1, trois u32 pour les octets de métadonnées JSON, le nombre de points et le nombre de colonnes incluant le temps. Métadonnées UTF-8, alignement sur huit octets, puis temps et signaux en f64. Maximum de 20 001 points et 16 signaux. |
| 29 et 30 | Écriture et lecture. MFM1, trois u32 pour les lignes, colonnes et plans, puis 64 octets de nom complété par des zéros. À partir de l’octet 80, plan réel puis plan imaginaire éventuel. La lecture prend le nom seul comme requête. |

Le simulateur de blocs déplace les vecteurs directement dans la trame. Les modèles physiques et projets avec import de variables construisent encore un résultat structuré en Rust. Le passage par les tubes natifs ou la mémoire WebAssembly implique des copies. Entre le worker et l’hôte, les tampons autonomes passent par transfert de propriété selon les [règles de Node](https://nodejs.org/api/worker_threads.html#considerations-when-transferring-typedarrays-and-buffers). Un fragment de tube ou de tampon mutualisé est recopié. Aucune mémoire partagée mutable entre extensions. Les webviews et l’import To Workspace ont encore des conversions.

### Balayage de fréquences

Le cache de session conserve au plus un couple entrée et résultat par fonction sinus ou cosinus pour les vecteurs de 256 à 65 536 éléments. Trois positions servent à différer l’admission afin de limiter les copies sur les grilles changeantes. Pour réutiliser un résultat, la forme, le type et les bits de chaque composante doivent correspondre, ou le tampon immuable doit être le même. Les écritures détachent les tableaux partagés. La réutilisation des plans FFT et le cache de résultats FFT restent distincts.

## Ajouts de la 0.33.0

### Transactions dans une session de l’API v1

```js
const api = await vscode.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
const session = api.createSession()
try {
    const {steps, vars} = await session.evaluateSequence(['x=6;', 'disp(x*7)'])
    console.log(steps[1].text, vars)
    await session.evaluate('y=x+1;')
} finally {
    session.dispose()
}
```

Les scripts partagent les variables dans l’ordre fourni. Chaque étape conserve sa portée de fonctions locales et renvoie `text` et `plots`. Le moteur sérialise `vars` une seule fois après la dernière étape. Une erreur de syntaxe, de résolution ou de calcul annule toutes les affectations du lot. Une interruption qui réinitialise entièrement le worker peut toujours faire perdre la session. Les fichiers externes restent résolus par `evaluate(code,files)`. L’API `evaluateBatch` conserve ses espaces indépendants.

L’opération 26 lit entre 1 et 32 sources, chacune précédée de sa taille UTF-8 sur quatre octets non signés en petit-boutiste. Entrée totale de 1 Mio au plus, sortie JSON limitée à 8 Mio. Le fil Node transfère la propriété du tampon dédié au worker. Le tube natif ou la mémoire WASM impose encore une copie. Les entrées réussies restent dans le journal natif pour la reprise. En mode automatique, une nouvelle session examine les commandes du lot avant le choix initial. Le moteur reste fixé même si une étape contient `clear`. Utiliser `session.clear()` séparément pour libérer le choix.

### Cache numérique

Le [cache](../core/src/cache.rs) retient une paire d’opérandes et un résultat pour `*`, `^` ou `\` sur matrices denses. La matrice gauche doit avoir au moins 16 lignes et 16 colonnes, avec au moins 8 colonnes à droite pour un produit. Le budget estimé est de 196 608 coefficients complexes. Un second emplacement couvre `fft(x)` ou `ifft(x)` sur une matrice partagée de 256 à 65 536 coefficients. Les formes, types et valeurs binaires des deux composantes sont comparés, y compris les zéros signés. Un stockage partagé identique évite le parcours. Toute écriture détache le tampon. Les scripts sont toujours interprétés. Le cache de spectre SVD préexistant est conservé. Un effacement global ou un remplacement par chargement MAT vide ces caches.

Voir le [périmètre des fonctions d’image](imaging.md), le [produit vectoriel](recherche-0.33.md) et les [mesures dans l’oscilloscope](scope.md).

## Ajouts de la 0.32.0

Dans VS Code, `auto` diffère le premier choix jusqu’au calcul. Le worker privilégie le natif pour les simulations, les lots isolés, Excel, les entrées à partir de 65 536 octets ou unités UTF-16 et certains motifs de calcul matriciel, de filtrage ou de résolution. Sous Linux x64, les appels à `fft` et `ifft` privilégient aussi le natif. Sur le [premier banc de la 0.32](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49774700115), le script FFT à 8 192 points prend 0,244 ms en natif contre 0,417 ms en automatique avec WebAssembly. Cette mesure ne prédit pas le coût de toutes les tailles de FFT. Sous Windows x64, les produits détectés via un constructeur de matrice sont orientés vers le natif à partir d’une première dimension littérale de 192, seuil intermédiaire entre les essais 128 et 256. Les appels simples à `filter`, `filtfilt` et `step` restent en WebAssembly. La détection lexicale peut se tromper, notamment pour des noms surchargés ou des chaînes. Elle n’exécute aucun script d’essai. En dehors de VS Code, le worker sans option conserve son mode fixe pour les comparaisons.

Après une première modification réussie, les lectures et écritures restent sur le moteur propriétaire. Seules les opérations indépendantes explicitement listées peuvent utiliser l’autre moteur. Même `inspect` lit le résumé des variables et doit respecter ce choix. Le cœur WebAssembly de secours du natif reste distinct du cœur local. La commande `clear` seule réautorise un choix, contrairement à `clear x`. Les limites du journal, les délais et la reprise sur panne restent applicables.

`npm run package:native` exige un hôte Node et une cible Rust concordants. Les tests de `test/check_vsix.py VERSION CIBLE --smoke` vérifient le format PE, ELF ou Mach-O, l’architecture, les droits Unix et l’exécution du worker extrait avec les deux moteurs.

## Ajouts de la 0.31.0

### Algèbre linéaire

Pour des matrices réelles finies, le chemin SIMD128 de WebAssembly multiplie les blocs de quatre lignes et quatre colonnes quand les dimensions extérieures sont divisibles par quatre et la dimension commune vaut au moins 16. Les autres formes gardent le chemin général. Une puissance entière sur matrice réelle de taille suffisante conserve les résultats intermédiaires réels lors des élévations au carré. Un dépassement numérique intermédiaire ramène le calcul sur le chemin habituel pour propager Inf et NaN. Le plafond de 50 millions de multiplications par produit reste actif.

### Sous-systèmes imbriqués

Chaque bloc dépend de la commande englobante la plus proche. Un port de commande interne dépend lui-même de la commande de son parent. Quand le parent se met en pause, les descendants conservent leur mémoire de front et leurs états. Quand il redémarre avec `StatesWhenEnabling="reset"`, les états, sorties initiales et mémoires de front de ses descendants sont réinitialisés avant le prochain calcul. Un seul port de commande est accepté par niveau. Les états continus internes restent exclus. Dans [cascade_active.mdl](../examples/cascade_active.mdl), la trace de 0 à 12 s au pas de 1 s est `[-1 9 9 9 9 9 9 1 1 1 1 1 1]`. La liaison de commande est lue en MDL et SLX. L’éditeur ne crée pas les ports de commande.

### Machine triphasée et modulation de largeur d’impulsion

Le bloc local `PMSM` reçoit trois tensions de phase A, B et C en volts. Le modèle suppose un neutre flottant, une inductance identique sur les axes d et q et un flux sinusoïdal. L’axe d coïncide avec A pour un angle mécanique nul. Les paramètres sont `PolePairs`, `StatorR` (Ω), `StatorL` (H), `MagnetFlux` (Wb), `Inertia` (kg·m²), `Friction` (N·m·s/rad) et `LoadTorque` (N·m). `InitialD`, `InitialQ`, `InitialSpeed` et `InitialAngle` règlent les états. `MotorOutput` sélectionne `speed` (rad/s), `angle` (rad), `currentA`, `id` ou `iq` (A), ou `torque` (N·m). Le solveur intègre le modèle tournant et les essais le comparent à une intégration indépendante dans le repère statorique. Les pertes fer, la saturation magnétique et les machines saillantes restent hors périmètre.

`PWMBuck` applique 0 ou `DCBus` pour une consigne comprise entre 0 et 1. `PWMBridge` commute entre les deux polarités du bus avec une commande comprise entre −1 et 1, convertie en rapport cyclique par `(u+1)/2`. La consigne est limitée à son intervalle et prélevée au début de chaque période. La largeur haute est arrondie au nombre de pas le plus proche. `1/SwitchingFrequency` doit être un multiple entier du pas de base avec au moins deux pas par période. Les sous-pas du solveur gardent la tension constante. Pour [decoupage.mdl](../examples/decoupage.mdl), 24 V, 100 Hz et 25 % donnent cinq pas hauts sur vingt et 6 V en moyenne au pas de 0,5 ms. Aucun temps mort ni réseau de composants conservatifs n’est simulé.

### Traitement des images

Les fonctions ci-dessous manipulent des tableaux réels finis en double précision dans le moteur Rust. Les intensités de référence vont de 0 à 1. Elles n’ouvrent pas directement de fichiers PNG ou JPEG.

| Appel | Périmètre |
|---|---|
| `rgb2gray(rgb)` | Tenseur de trois plans couleur vers une matrice de luminance |
| `mat2gray(A)`, `mat2gray(A,[min max])` | Normalisation et écrêtage |
| `imcomplement(I)` | Complément à 1, conservation du type logique |
| `graythresh(I)`, `imbinarize(I[,t])` | Seuil global d’Otsu sur 256 niveaux ou seuil explicite, masque logique pour les valeurs strictement supérieures |
| `imfilter(I,h,...)` | Corrélation par défaut ou `conv`, sortie de même taille, noyau impair en 0.31. Depuis 0.33, [noyaux pairs et sortie complète](imaging.md). Bord constant, `replicate`, `symmetric` ou `circular` |
| `imgaussfilt(I[,sigma])` | Gaussienne séparable, sigma par défaut 0,5 et rayon arrondi à l’entier supérieur de 2 sigma, bord répliqué |
| `medfilt2(I,[m n])` | Fenêtre impaire de 1 à 31, par défaut 3 × 3, bord nul ou `symmetric` |
| `imresize(I,[m n],méthode)` | `nearest` ou `bilinear` explicite, support élargi à la réduction pour le bilinéaire |

Le plafond est d’un million d’éléments et de 32 millions de contributions par passe. Les vues `imagesc` sont limitées à 10 000 pixels chacune. Les contrôles portent sur les formes utilisées dans [segmentation.m](../examples/segmentation.m) et les jeux de référence. Les images entières typées, les options adaptatives et les traitements de volumes ne sont pas couverts.

## Ajouts de la 0.30.0

### Traitement du signal

`fir1(n,Wn[,mode])` renvoie les coefficients en ligne. L’ordre entier va de 1 à 512. Une fréquence normalisée donne un passe-bas (`low`) ou un passe-haut (`high`), deux fréquences croissantes donnent un passe-bande (`bandpass`) ou un coupe-bande (`stop`). Les bornes sont strictement comprises entre zéro et Nyquist (1). Le moteur applique une fenêtre de Hamming symétrique et normalise le gain au centre de la première bande passante, à zéro ou à Nyquist selon le cas. Un ordre impair devient pair pour `high` et `stop`. Les fenêtres personnalisées et les autres options restent hors périmètre.

`filtfilt(b,a,x)` accepte des coefficients réels finis et traite un vecteur ligne ou chaque colonne d’une matrice réelle ou complexe. Le calcul prolonge chaque extrémité par réflexion impaire sur `3*(max(length(a),length(b))-1)` échantillons, initialise chaque passe à l’équilibre, filtre en forme II transposée puis retire le prolongement. Il faut un signal plus long que ce prolongement, `a(1)` non nul et un gain continu défini. Limites de 4 096 coefficients par vecteur et 32 millions de produits taille × longueur du filtre. Les sections du second ordre et la compensation de filtres instables restent hors périmètre.

### Commandes de sous-systèmes

Le lecteur identifie `EnablePort` ou `TriggerPort` et leur liaison de commande MDL ou SLX. À chaque instant de grille, une valeur strictement positive active le premier. Le second utilise `TriggerType` parmi `rising`, `falling` et `either`, avec une commande précédente initialisée à zéro. Un franchissement passant par zéro compte une seule fois. Les étapes internes du solveur ne consomment aucun front. `StatesWhenEnabling` règle la reprise des états, `OutputWhenDisabled` le comportement des sorties, avec `held` ou `reset` et la valeur `InitialOutput`.

Ce profil vise les gains, sommes, constantes, saturations, zones mortes, expressions scalaires et états discrets au pas de grille. Les commandes imbriquées ou combinées et les états continus internes sont refusés. Les impulsions entièrement entre deux instants de grille peuvent être manquées. Dans [activation.mdl](../examples/activation.mdl), la trace attendue de 0 à 8 s par pas de 1 s est `[-1 9 1 1 1 2 5 5 5]`.

### Entraînement à courant continu

Les trois blocs de la palette utilisent des signaux scalaires en unités SI. `AveragedHBridge` et `AveragedBuck` multiplient `DCBus` par une consigne limitée respectivement à [−1, 1] et [0, 1]. `DCMotor` reçoit cette tension et intègre deux états couplés à vide.

```text
ArmatureL · di/dt = V − ArmatureR · i − MotorK · ω
Inertia · dω/dt = MotorK · i − Friction · ω
```

`InitialCurrent` et `InitialSpeed` valent zéro par défaut. `MotorOutput` sélectionne `speed` (rad/s) ou `current` (A). Les essais comparent la solution du [montage](../examples/moteur.mdl) à la réponse analytique pour des coefficients unitaires et une entrée de 12 V. Ces blocs n’émulent ni le format des composants physiques propriétaires ni les pertes de commutation, le couple résistant externe ou les ports mécaniques conservatifs.

## Ajouts de la 0.29.0

### Ajustement de données

`[x,resnorm,residual,exitflag,output]=lsqnonlin(fun,x0,lb,ub)` minimise la somme des carrés d’un vecteur de résidus réels. On peut omettre les deux bornes, passer `[]` pour un côté libre ou donner un vecteur de même longueur que `x0` par côté. Le moteur projette le point initial dans l’intervalle. La solution conserve la forme de `x0` et le résidu celle du résultat de `fun`. L’algorithme utilise des différences finies dans les bornes, un gradient projeté et des pas amortis. Les seuils de succès sont 10⁻¹⁰ sur le résidu maximal ou 10⁻⁹ sur le gradient projeté. Les codes locaux 1, 0 et −2 indiquent succès, limite de 64 itérations et stagnation. Examiner le coût même en cas de succès. Le modèle accepte 1 à 32 inconnues et de 1 à 4 096 résidus. Contraintes générales, jacobien fourni, options et multiplicateurs ne sont pas gérés. Les codes et itérations peuvent différer de MATLAB.

### Sessions persistantes de l’API v1

```js
const session = api.createSession()
try {
    await session.evaluate('x=21;')
    const reply = await session.evaluate('disp(2*x)')
    const bytes = await session.saveMat()
    await session.clear()
    await session.loadMat(bytes)
    console.log(reply.text, await session.runtime())
} finally {
    session.dispose()
}
```

Une session sérialise ses appels et garde ses variables entre deux calculs réussis. Une erreur de script annule les affectations du calcul en cours. Un arrêt du worker ou un dépassement de délai peut réinitialiser cet espace. Le premier calcul démarre le moteur choisi. La récupération native et le secours WebAssembly suivent les mêmes règles que dans l’éditeur. L’API autorise huit sessions ouvertes par instance. Libérer chaque session en fin d’usage. L’extension ferme les sessions restantes à sa désactivation. `api.evaluate` et `api.evaluateBatch` restent isolés.

### Sous-systèmes et MOSFET

`local` limite une étiquette au système d’origine. `global` l’étend aux sous-systèmes virtuels du même domaine. `scoped` prend pour racine le plus proche ancêtre déclarant `GotoTagVisibility` avec la même étiquette, système courant inclus. Les références de modèles et `TreatAsAtomicUnit=on` créent des domaines séparés. Les déclarations ambiguës ou absentes renvoient une erreur. Ce routage n’ajoute pas la gestion des sous-systèmes déclenchés.

Le profil électrique local accepte `Cds` en F (zéro par défaut), `Vds0` en V et `BodyDiode` à `on` ou `off`. La diode optionnelle exige `Vf` en V et `Ron` en Ω strictement positifs. Elle conduit de la source au drain sur le canal N et en sens inverse sur le canal P. La charge capacitive utilise les états du solveur électrique. Les deux branches partagent la limite de taille du réseau. Les essais analytiques contrôlent la charge RC et la conduction inverse. La correspondance avec toutes les variantes de blocs Simscape n’est pas établie.

## Ajouts de la 0.28.0

### Calcul scientifique

- `[x,fval,exitflag,output]=fsolve(fun,x0)` accepte un vecteur ligne ou colonne réel, de 1 à 32 inconnues. Le résidu doit garder sa forme et avoir autant de composantes que le point initial. Le moteur approxime le jacobien par différences centrées, tente un pas de Newton puis une régularisation si nécessaire. Il réduit le pas jusqu’à diminution du résidu. Un résidu non fini interrompt le calcul. Le critère de succès (`1`) est un résidu maximal de 10⁻¹⁰. Un blocage donne `-2` et la limite de 64 itérations donne `0`. `output` contient `iterations`, `funcCount` et `algorithm`. Les options MATLAB, jacobiens fournis et systèmes rectangulaires ne sont pas gérés.
- `butter(n,[lo hi])` transforme le prototype analogique en passe-bande et `'stop'` en coupe-bande avant transformation bilinéaire. Les deux sorties sont les coefficients directs `b,a`. Les bandes très étroites peuvent être mal conditionnées. Les sections du second ordre et la conception analogique restent à ajouter.
- Une FFT réelle de longueur paire admissible regroupe les échantillons par paires puis écrit les fréquences conjuguées pendant la recombinaison. Le calcul à une sortie `svd(A)` retient au plus une matrice dense par session, dimensions de 8 à 256, et son spectre. L’égalité porte sur les dimensions et chaque coefficient. Les variantes à plusieurs sorties sont toujours recalculées.

### Profil électrique local

Dans [le modèle d’exemple](../examples/mosfet.mdl), `lconn:1` est la grille, `rconn:1` le drain et `rconn:2` la source. `N-Channel MOSFET (Ideal)` et `MOSFET (Ideal, Switching)` conduisent si Vg − Vs > Vth. `P-Channel MOSFET (Ideal)` conduit si Vs − Vg > Vth. Fournir `Vth` en V, `Rds_on` en Ω et `Goff` en S, tous strictement positifs. Le courant de grille est nul. Le test analytique couvre les deux polarités dans les trois modes de simulation. Ce profil explicite ne garantit pas la correspondance des ports d’un bloc SLX quelconque. Diode interne, capacités, thermique et commande par signal physique restent hors périmètre.

### API d’extension v1

`await api.evaluateBatch(['a=1;disp(a)','disp(a)','disp(3)'])` renvoie les résultats dans l’ordre, avec une propriété `error` pour le deuxième script. Chaque script dispose de son propre espace de travail. Aucune résolution de fichiers externes. Le lot entier est limité à 1–32 scripts, 1 Mio de JSON en entrée et 8 Mio en sortie. Le délai de calcul vaut pour le lot entier.

`simulateProject` et `simulate` utilisent une seule requête après démarrage. L’opération 24 reçoit une liste JSON `[codeOuNull,duree,pas,entree]`, un octet nul puis le fichier binaire. L’opération 25 reçoit le tableau JSON de scripts. Ces opérations isolées ne modifient pas la session interactive.

## Ajouts de la 0.27.0

Le démarrage du worker et la sélection du moteur disposent de 30 secondes. Chaque requête de calcul conserve son délai de 10 secondes à partir de l’envoi au moteur prêt.

- `sparse/solve.rs` effectue une élimination avec pivotage partiel par colonne. Les lignes actives et les colonnes de chaque ligne sont indexées sans tableau dense de taille n². Les arguments de droite de `mldivide` sont denses. Le solveur borne la dimension à 100 000, le nombre de coefficients stockés à 500 000 pendant l’élimination et les opérations principales à 50 millions. Un système singulier ou hors budget renvoie une erreur sans modifier la session.
- `pcg(A,b,tol,maxit,M)` accepte une matrice dense ou creuse et une colonne dense. La tolérance par défaut vaut 10⁻⁶ et la limite vaut min(n,20). Le point initial est nul. Le préconditionneur facultatif est diagonal réel strictement positif. Les indicateurs 0, 1 et 4 correspondent à la convergence, la limite d’itérations et une rupture numérique. Les opérateurs fonctionnels, la factorisation du préconditionneur et le point initial personnalisé restent à implémenter.
- `butter` produit une ou deux sorties en coefficients directs par transformation bilinéaire des pôles. Pour les ordres élevés et les coupures proches de 0 ou 1, cette représentation peut perdre en précision. Les formes analogiques, les sections du second ordre et la conception multibande restent à implémenter.
- La diode Foundation utilise la loi `i=Goff·v` jusqu’au seuil et `v=Ron·i+Vf·(1−Ron·Goff)` au-dessus. À chaque résolution, y compris les étapes de TR-BDF2, le moteur recalcule les états de conduction et réutilise jusqu’à huit matrices inverses par pas. Une oscillation entre régimes ou plus de 32 essais provoque une erreur. La commutation est évaluée aux instants de résolution, sans localisation continue du franchissement. Un pas plus petit peut être nécessaire.
- Les exemples `examples/solveurs.m` et `examples/butterworth.m` illustrent les nouveaux calculs. L’exemple `examples/diode.mdl` vérifie aussi la lecture d’un seuil en millivolts. Le modèle `mfv_diode.slx` est produit par `test/parity/divider.m` dans le banc de référence.

## Ajouts de la 0.26.0

- `sparse.rs` stocke des colonnes compressées partagées. Les indices en mémoire commencent à zéro. Les triplets MATLAB commencent à un, restent stables au tri et les doublons numériques sont additionnés avant suppression des zéros. Les doublons logiques utilisent le OU. Le budget de session compte les pointeurs et les couples indice/valeur. Les deux dimensions sont limitées chacune à un million et leur produit doit tenir dans `usize`. Le lecteur MAT niveau 5 exige des lignes strictement croissantes dans chaque colonne.
- `speye(n)`, `speye(m,n)`, `sparse(A)`, `sparse(m,n)` et `sparse(i,j,v[,m,n])` alimentent `find`, `nnz`, `full`, `issparse`, les transposées, les produits mixtes et les opérations entre deux matrices creuses compatibles (`+`, `-`, `.*`, `*`). Pas d’expansion dense implicite. Utilisez `full(S(i,j))` pour extraire un scalaire dense.
- Le mode raide des réseaux électriques linéaires applique TR-BDF2 avec γ = 2 − √2. Les étapes trapézoïdale et BDF2 partagent la matrice du système. Les fronts des sources découpent les intervalles avant intégration. Les tests RC et RL vérifient la convergence d’ordre deux et l’amortissement d’un régime rapide.
- L’opération 23 transmet le texte UTF-8 d’un projet sans fichiers résolus. Une dépendance manquante relance la résolution via l’opération 6. Seules les exécutions réussies sont rejouées en cas de repli sur WebAssembly.
- `pwelch` et `periodogram` utilisent les plans FFT du moteur et évitent de reconstruire les fréquences négatives des transformées réelles compactées. Le banc `node docs/bench-versions.cjs ancien/worker.js nouveau/worker.js native isolated legacy-project` mesure séparément FFT, colonnes, Welch et envoi de source avec les workers extraits des deux VSIX. Remplacez `native` par `wasm` pour les versions portables. Omettez `legacy-project` si les deux éditions sont au moins en 0.26.0 et transmettent déjà le code brut.

## Ajouts de la 0.25.0

- Sur des vecteurs et matrices réels, [movmin](https://www.mathworks.com/help/matlab/ref/movmin.html) et [movmax](https://www.mathworks.com/help/matlab/ref/movmax.html) utilisent une file monotone par ligne ou colonne. La fenêtre avance en temps linéaire. Les valeurs manquantes sont ignorées par défaut. Une fenêtre entièrement manquante produit NaN. Les grilles temporelles irrégulières et le remplissage des bords restent à implémenter.
- La [zone morte à seuils fixes](https://www.mathworks.com/help/simulink/slref/deadzone.html) utilise LowerValue et UpperValue. L’exemple [zone-morte.mdl](../examples/zone-morte.mdl) fait passer une rampe de 3 à −0,5 par deux seuils asymétriques. Le [générateur SLX](../test/parity/deadzone_reference.m) teste la même configuration sur 201 instants.
- La [référence Simscape](../test/parity/divider.m) inclut une alimentation de −5 V et deux résistances de 3 kΩ et 1 000 Ω. La tension aux bornes de la deuxième résistance vaut −1,25 V.
- Les puissances de matrices carrées pour les exposants entiers de −64 à 64 utilisent des carrés successifs. Les arrondis peuvent différer d’un produit répété dans un ordre différent.

## Exécution dans VS Code à partir de la 0.24.0

Le [processus de calcul](../core/src/bin/mfv-worker.rs) échange sur ses tubes standard avec le [worker](../extension/src/worker.ts). Il envoie la signature `MFV1` au lancement. Chaque demande commence par deux entiers u32 petit-boutistes donnant le numéro d’opération et le nombre d’octets. La réponse est précédée d’une longueur i32 signée, négative pour une erreur de calcul. Les résultats binaires restent des octets. Les autres réponses sont en JSON UTF-8. Les requêtes sont limitées à 32 Mio, ou 128 Mio pour la lecture d’une toolbox. Le client natif limite les réponses à 256 Mio.

Seul le binaire embarqué de la plateforme ciblée peut démarrer. Les sources et les fichiers sont transmis en mémoire. La version portable ne lance aucun processus de calcul externe. Dans un espace sans confiance, l’extension privilégie WebAssembly si VS Code autorise son activation. Les deux éditions partagent le répartiteur Rust `handle`. L’interface de commande `mfv-core` reste distincte.

Le journal en mémoire conserve les exécutions réussies, leurs fonctions résolues, les imports de données et de traces. Les essais de résolution incomplets et les calculs en erreur en sont exclus. Un chargement MAT réussi remplace les variables et leur historique. La reprise recalcule les résultats et peut donc introduire des écarts d’arrondi. Elle suppose des entrées déterministes et ne garantit aucune restauration après un arrêt du worker ou de VS Code.

## Comparer les résultats à MATLAB

Le [workflow de référence](../.github/workflows/numerical.yml) exécute des scripts déterministes avec MATLAB R2025b sous Linux et produit des fichiers MAT au format v7. Il crée aussi cinq modèles Simulink et cinq circuits Simscape. Les dix modèles sont enregistrés en SLX puis simulés par le moteur Rust. Le rapport compare les données au même instant sans réinterpolation.

- [Algèbre et calcul](../test/parity/arrays.m) couvre entre autres la résolution de systèmes, les valeurs singulières, les pseudo-inverses réelle et complexe, un zéro et une intégrale.
- Les [fenêtres glissantes](https://www.mathworks.com/help/matlab/ref/movmean.html), les différences d’ordre deux et trois et les deux états finaux d’un filtre sont comparés dans [dsp.m](../test/parity/dsp.m).
- Le [générateur d’impulsions](https://www.mathworks.com/help/simulink/slref/pulsegenerator.html) est testé par [pulse_reference.m](../test/parity/pulse_reference.m). Une variante du diviseur compare la conversion de 0,012 kV à 0,005 kHz vers une mesure en mV. Le circuit à deux sources commandées est vérifié séparément par la loi des nœuds dans [dynamics.rs](../core/tests/dynamics.rs).
- [Calcul spectral et convolution](../test/parity/dsp.m) couvre les FFT réelles, [ifft symétrique](https://www.mathworks.com/help/matlab/ref/ifft.html), [hilbert](https://www.mathworks.com/help/signal/ref/hilbert.html), [conv2](https://www.mathworks.com/help/matlab/ref/conv2.html) et le produit 2 × 2.
- [Signal](../test/parity/spectrum.m) vérifie la FFT directe et inverse, les réponses fréquentielle et impulsionnelle et les états de filtres complexes et segmentés.
- [Tableaux multidimensionnels](../test/parity/tensor.m) vérifie les transformées sur un volume, par page et sur le troisième axe, le décalage, le changement de taille et les dimensions unitaires.
- [Commande](../test/parity/control.m) vérifie des réponses temporelles et la discrétisation d’un système à plusieurs entrées et sorties.
- [Simulink](../test/parity/reference.m) crée un transfert du premier ordre avec intégration `ode4` au pas de 10 ms sur 2 secondes. Le [second modèle](../test/parity/dynamic.m) teste la [saturation dynamique](https://www.mathworks.com/help/simulink/slref/saturationdynamic.html) sur une rampe qui traverse les deux limites. Le [troisième modèle](../test/parity/ramp_reference.m) intègre une [rampe](https://www.mathworks.com/help/simulink/slref/ramp.html) décroissante à départ différé.
- [Simscape](../test/parity/divider.m) mesure la tension aux bornes d’une résistance de 2 kΩ en série avec une résistance de 1 kΩ sous 12 V. La cible analytique de 8 V est vérifiée dans Simscape avant la comparaison. Une variante règle le [convertisseur](https://www.mathworks.com/help/simscape/ref/pssimulinkconverter.html) de sortie en millivolts et doit produire 8 000. Le second circuit utilise une [source alternative](https://www.mathworks.com/help/simscape/ref/acvoltagesource.html) de 12 V crête à 5 Hz avec un déphasage de 30°. Les sources de courant alternatif sont couvertes localement par un test analytique dans [dynamics.rs](../core/tests/dynamics.rs).

Le [comparateur](../test/parity/compare.py) exige la même forme, des valeurs finies et `abs(rust - référence) <= 2e-9 + 2e-7 * abs(référence)` pour chaque élément. Chaque sortie garde son nombre d’éléments et son erreur absolue maximale. Une matrice transposée échoue même si elle contient les mêmes nombres. Le premier [essai MATLAB et Simulink](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49508944621) couvre 35 sorties et 2 975 valeurs sans le circuit électrique.

### Campagne de la version 0.22.0

Le [banc de référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49531278814) vérifie **65 sorties sur 65 et 20 648 valeurs** dans le moteur natif et le VSIX. Il couvre notamment la FFT, la SVD, les produits complexes, une rampe intégrée sous Simulink et une tension mesurée en millivolts sous Simscape. Les six scénarios chronométrés contrôlent séparément 43 202 valeurs.

Sur la matrice réelle de rang déficient de taille 4 × 7, le calcul avec vecteurs renvoyait auparavant une première valeur singulière de 2,89427 au lieu de 2,87751. Le moteur vérifie désormais la somme des carrés des valeurs singulières par rapport au carré de la norme de Frobenius de la matrice. Si l’écart relatif dépasse `1e-12`, il relance la décomposition avec un seuil plus élevé, puis signale une erreur si le contrôle échoue. Le banc vérifie aussi la reconstruction `U*S*V'`.

Utiliser les références correspondant à la version du comparateur. Les archives antérieures à la 0.22.0 ne contiennent pas les nouveaux fichiers MAT et SLX.


### Campagne de la version 0.23.0

Dans le [premier essai du circuit](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49547099091), Simscape R2025b a refusé `uV` sur la source alternative. Cette unité reste disponible en entrée du moteur Rust. Le banc de référence utilise désormais `kV` avec une sortie en `mV`.

Le [banc de référence MATLAB R2025b](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49549406966) vérifie **76 sorties sur 76 et 29 140 valeurs** dans le moteur natif et le VSIX. Les nouveaux cas couvrent les fenêtres glissantes, les différences successives, les états d’un filtre, un train d’impulsions et un circuit alimenté en kilovolts avec sortie en millivolts. Les six scénarios chronométrés contrôlent séparément 43 202 valeurs.

Les archives des versions précédentes ne contiennent pas toutes les références demandées par ce comparateur.

### Rejouer sans MATLAB

Dans les artefacts du workflow, décompressez l’archive `reference-…` dans un répertoire local. Depuis la racine du dépôt, avec Python, NumPy et SciPy, passez le dossier contenant les MAT et SLX.

```sh
cargo build --release --locked --manifest-path core/Cargo.toml
python test/parity/compare.py /chemin/reference/test/parity
```

Pour le VSIX, définissez `MFV_VSIX` avec le chemin d’un paquet de confiance et utilisez la même commande Python avec Node disponible. Le test démarre le fichier `worker.js` livré et son module WebAssembly par défaut. Pour vérifier le binaire du VSIX de votre plateforme, définissez aussi `MFV_EXPECT=native`. Une bascule vers WebAssembly fait alors échouer le contrôle. `MFV_REPORT` permet de choisir le fichier JSON de destination. Les références de la première génération couvrent 35 sorties, les suivantes ajoutent le circuit physique. La génération n’installe rien dans le VSIX. Le [second essai](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/49510193360) a contrôlé les 36 sorties, circuit inclus, avec le binaire et le moteur WebAssembly. Le workflow peut être relancé manuellement depuis Actions ou par un changement du banc sur main.

### Nouveautés du simulateur 0.20.0

- Matrices `A`, `B` et `C` et vecteur initial depuis la session ou le panneau pour les blocs d’état à entrée et sortie scalaires. Les lignes sont séparées par `;`. Les matrices sont limitées à 16 × 16 et `D` reste scalaire.
- Les intégrateurs acceptent des bornes et un deuxième port de condition initiale, lu au démarrage. La projection est faite après chaque intervalle accepté. La recherche exacte des franchissements de seuil reste à faire.
- PI continu parallèle avec blocage ou compensation de saturation. Le bloc PID limité n’accepte que la dérivée nulle dans ce mode. Maintien du premier ordre à partir d’une source discrète directe, signaux carrés et sinusoïdaux, produit ou quotient de deux transferts continus propres.
- `filter(b,a,x,zi,dim)` prend en charge les matrices réelles ou complexes sur les dimensions 1 et 2. Un vecteur de délais par voie est renvoyé en colonne par `[y,zf]`. Utilisez `[]` pour démarrer à zéro. Les tableaux de rang supérieur restent exclus.

## Scripts

```matlab
A = [3 1; 1 2];
b = [9; 8];
x = A\b
disp(A(:,end))
v = zeros(1,5);
for k = 1:5
    v(k) = k^2;
end
plot(v)
```

- Les tableaux denses non vides sont stockés en colonnes. Les indices commencent à 1. Les sélections comprennent `A(:)`, `A(i,j)`, `end`, les vecteurs d'indices et les intervalles décroissants. Les affectations indexées nécessitent une matrice déjà dimensionnée.
- Le langage inclut les commentaires `%`, les continuations `...`, la suppression d'affichage par point-virgule, les blocs matriciels, `break`, `continue`, `for` sur un vecteur ligne, `while`, `if/elseif/else` à condition scalaire et `clear` (espace complet ou variables nommées). Une erreur annule les affectations du bloc soumis. Le numéro de ligne est relatif au texte exécuté.
- Le calcul comprend les quatre opérations, les divisions gauche et droite sur matrices carrées, les puissances matricielles entières de −64 à 64, les opérateurs élément par élément, la transposition, les comparaisons numériques et l'expansion des dimensions unitaires.
- Fonctions disponibles selon leur signature courante dans [matrix.rs](../core/src/matrix.rs) — `linspace`, `zeros`, `ones`, `eye`, `reshape`, `size`, `length`, `numel`, `inv`, `transpose`, `sum`, `mean`, `prod`, `std`, `min`, `max`, `norm` vectorielle, `norm2`, `distance_points`, `sin`, `cos`, `tan`, `exp`, `sqrt`, `abs`, `log`, `log10`, `round`, `floor`, `ceil`. Les deux fonctions géométriques reprennent le comportement des helpers du dépôt.
- `disp` affiche un aperçu de 12 lignes et 10 colonnes. `plot(y)` et `plot(x,y)` produisent des séries de points, tracées par VS Code. La CLI affiche uniquement la sortie texte.
### Fonctions et données composées

- Les définitions locales suivent le corps du script. Chaque fonction se termine par `end`. La CLI et VS Code cherchent aussi une fonction appelée dans le fichier voisin homonyme, avec un maximum de 16 fichiers de 1 Mio chacun. Les fichiers externes doivent contenir uniquement des définitions. Aucun parcours du PATH MATLAB. Exécuter le fichier entier pour inclure ses définitions locales.
- Arguments positionnels, sorties simples et multiples, `nargin`, `nargout`, `return` et récursion jusqu'à 24 appels. Les variables locales ne modifient pas les variables de l'appelant. Un fichier définissant uniquement des fonctions ne produit pas de résultat à lui seul.
- Les structures scalaires acceptent `struct('nom',valeur)`, les champs imbriqués et `fieldnames`, `isfield`, `isstruct`. Les tableaux de cellules acceptent `cell(m,n)`, `{a,b;c,d}`, la sélection `C(:,1)`, l'accès au contenu `C{1,2}` et l'affectation dans les dimensions existantes. `cell2mat` concatène des blocs numériques compatibles. Les littéraux textuels simples et doubles sont représentés en caractères, sans classe string distincte.
- Les suffixes `i` et `j` restent imaginaires si une variable masque la constante. Utiliser `complex`, `real`, `imag`, `angle`, `abs`, `conj`, `isreal`. La transposition `'` conjugue les valeurs et `.'` les conserve. Les fonctions élémentaires, les produits et les systèmes carrés acceptent les complexes. Pour un graphique utiliser les parties réelles, imaginaires ou le module.
- [RustFFT](https://github.com/ejmahler/RustFFT) fournit les transformées. `fft` et `ifft` travaillent sur la première dimension non singleton. `fft(A,[],2)` traite chaque ligne. Un nombre de points explicite tronque ou complète par des zéros. `fft2` et `ifft2` traitent les deux premiers axes de chaque page. [`fftn`](https://www.mathworks.com/help/matlab/ref/fftn.html) et `ifftn` traitent toutes les dimensions, avec une taille facultative par axe. `fftshift` et `ifftshift` acceptent un axe explicite ou toutes les dimensions. L'inverse divise par la longueur de chaque axe. [Référence MATLAB](https://www.mathworks.com/help/matlab/ref/fft.html).
- Les classes, les fonctions imbriquées, les calculs N-D généraux, les listes de valeurs de plusieurs cellules, la couverture complète des toolboxes et les tableaux vides de dimensions arbitraires restent hors périmètre. Les tests comparent des comportements précis. Les valeurs non finies et systèmes mal conditionnés peuvent diverger de MATLAB.

### Fonctions anonymes et filtrage

- `f = @(x,y) x.^2+y` capture les variables référencées par valeur. Un seul résultat, une expression et un nombre exact d'arguments sont attendus. Les références nommées comme `@sin` sont résolues dans le projet de l'appel. `feval` accepte ces fonctions. `arrayfun` et `cellfun` traitent un tableau de 10 000 éléments maximum avec des résultats numériques ou logiques scalaires de même classe. Les options supplémentaires telles que `UniformOutput` sont exclues.
- Un handle reste disponible dans la session. Si un handle subsiste, même dans une structure ou une cellule, l'export MAT échoue explicitement. Retirez la variable concernée avec `clear f` avant export.
- Les comparaisons, `true`, `false`, `logical`, `islogical`, `isfinite`, `isnan`, `isinf`, `~`, `&`, `|`, `xor`, `any` et `all` renvoient des logiques. Les opérateurs scalaires `&&` et `||` évitent l'évaluation du second opérande lorsque le premier suffit. Utilisez `double` pour convertir un masque en valeurs numériques.
- `A(A<0)=0`, `A(mask,:)` et `A(:,mask)` fonctionnent dans les dimensions existantes. Une sélection linéaire de matrice suit l'ordre des colonnes. Les sélections numériques vides sont ramenées à `[]` sans conserver leur orientation. `find` accepte jusqu'à trois sorties, une limite et la direction `first` ou `last`. `nnz` compte les valeurs non nulles. La suppression de lignes avec `A(mask,:)=[]` reste hors périmètre.

## Essai de compatibilité 0.19.0

### Échanger des données

Dans un espace de confiance, la visionneuse propose **Lire les variables** pour les paramètres reconnus et **Importer les sorties** pour le dernier résultat calculé. Une modification des réglages masque l’import jusqu’au prochain calcul. Les deux opérations sont explicites. Le panneau ne fournit ni code ni matrice de sortie à importer. Le moteur conserve le dernier résultat côté extension. Une collision de nom ou une sortie invalide annule l’import entier.

| Paramètre | Valeur dans un script | Champ manuel |
|---|---|---|
| Gain scalaire `K/(a+b)` | `K=4; a=1; b=1;` | Un champ par variable |
| `Signal:drive` | `drive=[0 0;1 1;2 0];` | `0:0 1:1 2:0` |
| `Coeffs:d` | `d=[1 2];` | `1 2` |
| `LTI:G` | `G=tf(1,[1 2]);` | `1 ; 1 2` |

Les signaux utilisent deux colonnes réelles et jusqu’à 1 024 points. Les vecteurs de coefficients contiennent au plus 17 éléments. La référence `cstblocks/LTI System` couvre un transfert continu à une entrée et une sortie, sans retard et à état initial nul. Les actions App Designer acceptent les conditions numériques `if`, `elseif` et `else`, les branches imbriquées et les affectations successives de champs. Les sorties proviennent de scalaires évalués dans une session séparée.

L’API v1 expose `await api.simulateProject(bytes, code, duration, step, input)`. Elle exécute le script donné par l’appelant dans une session neuve puis simule le premier système. La réponse contient les paramètres `bindings`, les courbes `result.traces` et les métadonnées `variables` en cas d’import. Le modèle ne déclenche aucun script de démarrage.

Le retard de transport utilise l’historique des points de grille validés et une interpolation linéaire. Un retard positif inférieur au pas provoque une erreur. Relais, jeu mécanique et limitation de pente mettent leur état à jour sur la grille. Les étiquettes `Goto/From` restent locales. Les groupes vectoriels ne se propagent pas à tous les opérateurs. À partir de la 0.20.0, l’import `To Workspace` restitue une matrice `[temps voie1 …]` selon la période et la décimation du bloc. L’oscilloscope conserve la grille complète. Les autres options de stockage, y compris la limite du nombre de points, ne sont pas appliquées.

### Mesurer les écarts

Après `npm ci` et `npm test` dans `extension`, exécutez `node test/corpus.cjs chemin/vers/archive.mltbx`. Ce test local facultatif lit les modèles et les applications en mémoire sans installer le paquet ni lancer ses scripts. Le corpus ne fait pas partie du VSIX.

- Empreinte SHA-256 du paquet mesuré le 15 décembre 2026, `246d9233b6b987d096802de03eac7b2ad049e311b5d548bfab60c97d731353ab`.
- Chaque système racine est simulé pendant une seconde avec un pas de 0,01 s et une entrée constante de 1. Le premier essai utilise le modèle seul. Le second fournit des scalaires et signaux synthétiques définis dans [le test](../extension/test/corpus.cjs). Il vérifie le dernier instant et la présence de traces finies de même longueur. Résultats respectifs sur 63 modèles SLX, 1 et 27 en 0.19.0, puis 1 et 43 en 0.20.0. Les paramètres de matrices absents reçoivent le scalaire d’essai 1, ce qui peut réduire artificiellement l’ordre des systèmes. Le second total inclut le premier. Un transfert d’essai peut changer la dynamique ou la nature discrète du système.
- Sur 51 applications MLAPP, le lecteur trouve 1 501 composants et 525 actions associées. La préparation statique en accepte 114. Aucun callback du paquet n’est exécuté. Les erreurs résiduelles incluent des paramètres symboliques, des modes PID et des blocs FMU.
- La justesse des calculs est testée séparément sur des cas déterministes dans [workspace.rs](../core/tests/workspace.rs). La comparaison avec les sorties originales de MATLAB et Simulink reste à faire.

## Extensions portables 0.18.0

### MEX et P-code

Le [lecteur Rust](../core/src/kernel.rs) reconnaît des calculs scalaires et matriciels dans une passerelle C à paramètres `nlhs, plhs, nrhs, prhs`. Les [exemples](../examples/extensions) définissent la syntaxe exacte. Ces fichiers de démonstration ciblent le lecteur intégré. Ils ne contiennent pas les contrôles d’arguments nécessaires pour une compilation native.

- [blend.c](../examples/blend.c) pondère deux matrices de même taille. Le second argument peut aussi être déclaré comme scalaire par `const double b = mxGetScalar(prhs[1]);` et utilisé sans indice. Ces exemples sont destinés à l’interpréteur Rust.
- [hypot2.c](../examples/extensions/hypot2.c) affecte un ou deux `double` avec `mxGetScalar` et renvoie un `mxCreateDoubleScalar`.
- [quadratic.c](../examples/extensions/quadratic.c) lit `mxGetDoubles` ou `mxGetPr`, crée une sortie de même taille et parcourt les éléments avec un indice `mwIndex`. Seuls les réels double 2D sont visés.
- Les opérateurs `+ - * /` utilisent l’arithmétique réelle double, même pour les constantes entières. Certaines fonctions mathématiques sont admises, notamment `sin`, `sqrt` et `fabs`. Aucun préprocesseur, compilateur, pointeur arbitraire ou appel externe. Une passerelle doit tenir dans 16 Kio ASCII et respecter la grammaire complète. Les résultats non finis sont refusés.

Les fichiers `.p` et MEX natifs sont inventoriés par extension. Leur contenu ne devient jamais une fonction Rust. Si une source compatible de même nom est disponible, elle est utilisée. Cela diffère de la priorité native et ne prouve aucune équivalence des résultats. Les sources `.m` et `.c` homonymes d’une même bibliothèque sont exclues en cas de conflit. Le [relais externe](../interop/README.md) utilise des fichiers MAT entre deux environnements. La vérification SciPy de cette interface ne démontre pas l’exécution du relais avec MATLAB.

### Applications

Le lecteur décompresse seulement le document `matlab/document.xml` de l’application et en extrait les paragraphes de code. La [vue App Designer](../extension/src/AppDesigner.ts) interprète des créations simples, valeurs et limites littérales, champs numériques, curseurs, cases à cocher, boutons, libellés et axes. Le code de démarrage et le modèle interne `appModel.mat` sont ignorés. Les actions `ButtonPushedFcn` et `ValueChangedFcn` explicites doivent utiliser `createCallbackFcn`. Un bouton déclenche le calcul. Le moteur accepte une suite bornée de calculs locaux, des sorties scalaires, `num2str` et `plot`. Les sorties sont mises à jour ensemble après succès. La mise en page, les états privés, les scripts externes et les autres callbacks ne sont pas reproduits. Dans les archives, le budget supplémentaire est de 12 Mio pour 128 fichiers `.mlapp` de 4 Mio maximum chacun.

### Blocs

- `Fcn` utilise `u` ou `u(1)`, `pi`, les opérations arithmétiques, la puissance et des fonctions mathématiques usuelles. L’expression est analysée une fois au début de la simulation. Les paramètres de modèle ne peuvent pas lancer du code.
- Le [lecteur SSC](../core/src/ssc.rs) reconnaît les déclarations, branches, unités et équations des cinq exemples. Depuis la 0.19.0, les noms locaux des bornes et variables, l’ordre des deux équations et des facteurs peuvent varier. Les conductances `G` en `S` et `W/K` sont ramenées à des résistances par inversion. Voir [Conductance.ssc](../examples/Conductance.ssc). Gardez les noms des paramètres, la structure des sections et les unités. Adaptez le nom du composant, le nom du fichier et le coefficient positif. Dans le modèle, utilisez un bloc `Reference` avec `SourceBlock` de la forme `custom_lib/Insulation` et `SourceType` égal au nom du composant. Un paramètre de bloc explicite remplace la valeur par défaut. Réouvrez le modèle après activation de la bibliothèque. Le solveur utilise les lois physiques déjà implémentées. Les composants SSC arbitraires et les S-Functions ne sont pas émulés.

L’API v1 ajoute `evaluateMex(source, code)` avec une fonction de session nommée `gateway`, `extractApp(bytes)` et `inspectComponent(source)`. Les [tests du moteur](../core/tests/portable.rs) et [tests du worker](../extension/test/core.test.cjs) couvrent les calculs, l’activation et des cas de refus.

## Bibliothèques et extensions

La version 0.17.0 ajoute les commandes `matlab-free.loadToolbox`, `loadLibrary`, `browseToolbox` et `unloadToolbox` sous le même préfixe. Le [lecteur Rust](../core/src/toolbox.rs) parcourt les archives ZIP ou MLTBX de 128 Mio maximum sans les déployer. Limites de 8 192 entrées, 12 Mio de contenu retenu, 512 fonctions ou classes de 1 Mio et 128 modèles de 4 Mio. Seul le premier niveau est lu dans un dossier. Les noms de fonctions ambigus, les répertoires `private`, `+package` et `@classe` sont écartés dans une archive. La résolution charge au plus 16 sources externes par exécution. Le code doit rester dans le sous-ensemble interprété et provenir d’une source de confiance.

L’[API version 1](../extension/src/Addons.ts) retourne des promesses. `evaluate(code, files)` accepte en option un dictionnaire de sources indexé par nom sans extension. Le résultat contient notamment `text`, `vars` et `plots`. `inspectMat(bytes)` et `readDiagram(bytes)` acceptent un `Uint8Array`. `simulate(bytes, duration, step, input = 1)` renvoie les temps et les traces du premier système autonome. Les sessions ne partagent ni variables ni bibliothèque avec l’éditeur. Pour tester une dépendance réelle, copiez le [compagnon de test](../extension/test/companion) dans un répertoire d’extensions isolé, définissez `MFV_COMPANION=1` et lancez [le test hôte](../extension/test/vscode.cjs) avec cette installation.

La copie d’un bloc convertit les paramètres reconnus et ne conserve aucun lien dynamique. Le sélecteur propose jusqu’à 256 blocs individuels ainsi que les sous-systèmes compatibles avec l’éditeur. Les bibliothèques masquées, composants physiques personnalisés et dépendances binaires restent hors périmètre.

## Calcul et simulation 0.17.0

- Le [circuit électrothermique](../examples/joule.mdl) impose une tension ou un courant continu à une résistance `R(T) = R (1 + alpha (T - T_ref))`. Le port `rconn:2` évacue la puissance vers la masse thermique. La température vérifie `m c dT/dt = P - (T - Ta)/Rth`, avec `P = V²/R(T)` ou `I² R(T)`. Le solveur TR-BDF2 accepte un raffinement adaptatif. Les bornes et unités de cet exemple définissent la topologie reconnue.
- Les régions `AND_STATE` d’une racine `SET_STATE` partagent une entrée échantillonnée et pilotent chacune une sortie distincte. Leurs hiérarchies exclusives sont indépendantes. Les actions d’entrée des feuilles affectent une constante. Les communications entre régions restent exclues.
- `[t,Y] = ode15i(F,tspan,y0,yp0)` résout jusqu’à 16 équations réelles implicites avec des résidus colonnes. Euler implicite, Newton et extrapolation par dédoublement du pas donnent une approximation adaptative. La méthode numérique diffère de celle du produit d’origine. Des conditions initiales incohérentes produisent une erreur.
- `[P,f] = pwelch(x,w,overlap,nfft,fs)` et `[P,f] = periodogram(x,w,nfft,fs)` calculent des densités unilatérales sur un vecteur réel. Indiquez tous les arguments. Pour Welch, un entier désigne une fenêtre de Hamming symétrique. Pour le périodogramme, `[]` correspond à une fenêtre rectangulaire. La FFT doit couvrir la fenêtre et rester sous 65 537 points.
- `quiver(U,V)` et `quiver(X,Y,U,V)` utilisent les composantes brutes sans mise à l’échelle automatique. Le lecteur FIG accepte les champs 2D numériques jusqu’à 4 096 vecteurs. Les objets 3D et callbacks de ce type ne sont pas interprétés.

## Éditeur et simulation

### Nouveaux calculs et limites

- **Intégration raide.** `[t,y]=ode23tb(f,tspan,y0)` résout des systèmes explicites réels avec 32 états au maximum. TR-BDF2 utilise deux étapes implicites, Newton et une jacobienne numérique. Les sous-pas sont ajustés par doublement. Les options MATLAB, matrices de masse, équations algébro-différentielles et événements continus ne sont pas interprétés. Sur le graphe de blocs, `solver=stiff` utilise TR-BDF2 au pas demandé, séparé aux discontinuités connues. Une non-convergence interrompt la simulation. Les réseaux physiques conservent leur solveur Euler implicite.
- **Réseaux physiques.** Le moteur réutilise le calcul nodal avec les couples vitesse et force, ou température et flux thermique. Il lit des blocs `Reference` avec `SourceType`, paramètres SI et connexions physiques explicites. Le [ressort amorti](../examples/ressort.mdl) associe une masse à un port, un ressort et un amortisseur linéaires. La vitesse relative est lue en m/s. Le [modèle thermique](../examples/thermique.mdl) utilise une masse de capacité égale au produit `mass * sp_heat`, une résistance et une température imposée en kelvins. Les exemples documentent les noms de paramètres et les bornes reconnus. Les autres couplages de domaines, les pertes non linéaires générales et les bibliothèques masquées ne sont pas traduits.
- **Stateflow.** Au maximum 32 états et huit niveaux sous la racine. Chaque région a un enfant initial. Une transition du parent est prioritaire et son compteur de pas survit aux transitions internes. Les transitions relient des états frères et les actions constantes sont limitées aux feuilles. Les transitions traversant plusieurs niveaux et les régions parallèles imbriquées sont exclues.
- **Filtres et statistiques.** `[H,f]=freqz(b,a,n,fs)` évalue des coefficients réels sur n fréquences de zéro inclus à la moitié de fs exclue. Sans fs, la fréquence est en rad/échantillon. `[h,t]=impz(b,a,n,fs)` utilise un nombre explicite d’échantillons. Les fenêtres `blackman` et `bartlett`, `sinc`, `nextpow2`, `mag2db`, `db2mag`, `pow2db` et `db2pow` complètent le traitement du signal. `median` sur des réels et `var` avec normalisation d’échantillon travaillent sur la première dimension non singleton.
- **Validation.** Les [essais des réseaux](../core/tests/networks.rs) comparent les réponses analytiques et la conservation d’énergie. Les [essais scientifiques](../test/science.py) vérifient les filtres par SciPy et génèrent un fichier SLX de test à états imbriqués. Ces vérifications portent sur des cas bornés. Elles ne démontrent pas une équivalence avec les solveurs propriétaires.

### Lecture et édition

L’import crée un nouveau MDL avec création exclusive. La projection utilise les blocs et paramètres reconnus par le lecteur Rust. Elle ne reconstitue pas les données non lues. L’éditeur conserve les sous-systèmes compatibles ayant 1 à 4 entrées et 1 à 4 sorties, avec 8 niveaux sous la racine et 100 blocs au total. Un repli vers une copie aplatie est proposé selon le modèle. Les fichiers voisins sont résolus comme dans la visionneuse, uniquement en espace de confiance. Les sorties deviennent des oscilloscopes. Les terminaisons restent sans sortie. En leur absence, la copie peut sonder une à quatre dynamiques. Un paramètre externe, une liaison physique, une sortie multiple ou un bloc inconnu peut empêcher la conversion. L’export SLX crée un nouveau conteneur XML depuis le MDL éditable. Le test WebAssembly vérifie la relecture par ce moteur. L’ouverture dans Simulink reste à qualifier.

Les Mux et Bus Creator regroupent de 1 à 32 voies scalaires dans le moteur, deux dans l’éditeur. Demux sépare les voies par position. Bus Selector les sélectionne par nom. Le moteur résout ces liaisons avant la simulation. Les bus virtuels nommés peuvent être imbriqués sur huit niveaux avec 32 feuilles au total. Les bus non virtuels restent exclus.

Avec `solver=adaptive` en dernier argument de `simulate`, ou **Adaptative** dans le panneau, le moteur compare un pas entier à deux demi-pas, puis subdivise si nécessaire. Le seuil relatif est de 10⁻⁷ en RK4 et 10⁻⁵ en Euler arrière, avec un plancher d’échelle de 0,01. Le calcul échoue si le budget ou la profondeur limite est atteint. Les transitions discrètes conservent leur cadence de base.

Les fonctions `conv`, `xcorr`, `hann`, `hamming`, `rectwin`, `polyval` et `interp1` ciblent des vecteurs de coefficients, de signaux ou de points. `interp1` accepte une grille croissante avec interpolation linéaire ou au plus proche. `diff` calcule la première différence. `cumsum`, `cumprod`, `rms`, `trapz` et `cumtrapz` traitent des vecteurs ou matrices denses. Pour les FIG numériques, `BinEdges` avec `BinCounts` ou `Values` préserve les largeurs de classes. `ThetaData` et `RData` donnent une projection cartésienne sans grille polaire.

L’éditeur conserve 80 modifications locales, y compris les déplacements, les branchements et le placement automatique. La resynchronisation du document réinitialise cet historique. La commande **Disposer** range les blocs par dépendance et coupe les cycles pour calculer leur position sans modifier les liaisons.

Le moteur gère les opérations logiques et arithmétiques scalaires, les commutateurs à trois entrées, les retards entiers de 0 à 1 024 pas et les conditions d’arrêt évaluées aux instants de sortie. Une entrée vectorielle constante de 2 à 64 composantes exige un Selector directement connecté à indice fixe commençant à 1. Les horloges numériques et les échelons échantillonnés exigent une période multiple du pas. Le PI discret limité est parallèle, à Euler avant, avec réinitialisation par niveau optionnelle, intégration conditionnelle ou retour d’écart. Le retard piloté par un port accepte une constante égale à la longueur déclarée. Les sources Uniform Random Number exigent des bornes égales pour cette étude déterministe.

Pour un Signal Editor à une sortie scalaire, fournir le scénario dans le panneau ou comme argument unique `"Signal:Nom du bloc=0:0 1:0 1:1 5:1"` de la CLI. Les temps sont croissants au sens large, commencent à zéro et admettent 1 024 points maximum. Les instants répétés codent un saut. L’interpolation est linéaire ou par maintien selon le modèle, avec maintien après le dernier point. La lecture automatique des objets Dataset du fichier MAT reste à faire.

Le lecteur prend en charge certains automates Stateflow hiérarchiques à états exclusifs, une entrée et une sortie scalaires. Les actions d’entrée affectent une constante. Une transition au plus est prise par pas, avec comparaison, `rise(x)`, `fall(x)` ou `after(n,tick)`. Les interactions entre régions parallèles, les événements diffusés et les actions générales restent exclus. La conversion Stateflow prend aussi en charge des graphes de jonctions sans état avec entrées et paramètres scalaires, une sortie, comparaisons simples et affectations de valeurs. Elle produit des blocs de comparaison et de sélection. Les branches non reconnues, les cycles et les appels de fonctions ne sont pas interprétés. Les tests `core/tests/decisions.rs` créent leur propre archive SLX en mémoire.

Dans un essai local sur dix fichiers SLX supplémentaires, tous ont fourni des traces avec des scénarios définis explicitement, un bruit nul pour l’étude de commande et une période de 0,1 ms pour le PI à entrée vectorielle. Les deux boucles anti-saturation ont été comparées à une résolution analytique par intervalle sur 6 001 instants chacune, avec un écart maximal inférieur à 2,2 × 10⁻¹². Ces essais ne mesurent pas la compatibilité générale avec les logiciels propriétaires.

## Format de l’éditeur depuis la version 0.13.0

Le fournisseur d’éditeur de texte personnalisé `matlab-free.blocks` s’appuie sur le document VS Code et sur les modifications versionnées. L’enregistrement et l’historique du document appartiennent à VS Code. Le bouton de simulation envoie la description des blocs au processus de l’extension. Il valide les types, les paramètres, les positions et les ports, produit le texte MDL puis utilise les mêmes opérations Rust `diagram` et `simulate` que la visionneuse. Aucun script du modèle n’est évalué.

Le format éditable accepte 100 blocs au total et 256 liaisons au maximum par niveau. Il est identifié par le nom de modèle `MATLABFreeDiagram`. Une lecture suivie d’une réécriture doit restituer le même texte, hors fins de ligne. Les noms de bloc sont uniques. Les paramètres sont numériques, avec un point comme séparateur décimal. Les matrices utilisent les espaces et les points-virgules de la syntaxe MATLAB. Les ports de somme sont ordonnés de haut en bas. Les boucles algébriques directes sont refusées à la simulation.

Depuis `extension`, `npm test` vérifie le passage par WebAssembly avec tous les blocs. Avec Playwright et Chrome disponibles, `node test/studio.cjs` exerce le panneau interactif et un adaptateur local de document. Le test `test/vscode.cjs` contrôle aussi l’ouverture du fournisseur dans VS Code.

## Périmètre de la version 0.12.0

**Systèmes multivariables.** Pour `ss(A,B,C,D)`, chaque dimension est limitée à 16. Les matrices doivent être réelles, finies et compatibles. `ssdata` et `c2d` par maintien d’ordre zéro conservent les canaux. `lsim` reçoit une matrice temps × entrées, utilise une interpolation linéaire et RK4 en continu, et accepte un état initial. `step` et `impulse` produisent des données temps × sorties × entrées. L’impulsion continue avec terme direct est refusée. `freqresp`, `bode` et `nyquist` retournent des tableaux sorties × entrées × pulsations. `dcgain` renvoie une matrice. Jusqu’à huit graphiques sont disponibles par exécution. `tf`, `series` et `feedback` restent SISO.

**Fichiers de modèles.** `ModelReference` accepte `ModelNameDialog` ou `ModelName` avec un identifiant simple. La résolution locale refuse les chemins, les liens symboliques et les paires ambiguës `.slx` et `.mdl`. L’extension exige un espace de confiance. La CLI résout les voisins du fichier passé en argument. Le moteur relie les interfaces par numéro de port et crée un état distinct pour chaque instance. Limites de 16 références, 128 systèmes et 32 Mio. Le pas de base sert de cadence pour une transition héritée. Les bus, les variantes, les espaces de paramètres par instance et les ordonnancements multitâches ne sont pas simulés.

**BLDC.** Le calcul analytique traite une machine étoile à vide avec bornes séparées, une source idéale de vitesse constante et un capteur de tension. Il utilise le flux maximal, le nombre de paires de pôles et la largeur du plateau mécanique. Le modèle suppose un déphasage électrique de 0 pour `axes_param=1` et de −π/2 pour `axes_param=2`. Cette correspondance des indices internes reste à comparer au moteur d’origine. Les profils tabulés, la commutation, le couple sous charge et les autres réseaux électromécaniques ne sont pas calculés.

**Classes.** Un fichier voisin `Nom.m` peut fournir une `classdef Nom` avec des propriétés publiques, des valeurs initiales littérales simples, un constructeur et des méthodes d’instance. Les objets ont une sémantique de valeur. Récupérez l’objet modifié en sortie de méthode. `class`, `isa`, `isobject` et `properties` permettent de l’inspecter. Les attributs, l’héritage, les objets handle et la sérialisation des instances dans MAT restent indisponibles.

**Intervalles.** `errorbar(y,e)`, `errorbar(x,y,e)` et `errorbar(x,y,bas,haut)` acceptent des écarts scalaires ou vectoriels non négatifs. Pour les FIG numériques, les paires `LData` et `UData` ou `YNegativeDelta` et `YPositiveDelta` sont lues. Les objets graphiques opaques et les barres horizontales restent hors périmètre.

## Simulation et automatique

Depuis la version 0.11.0, les exemples [sampled.m](../examples/sampled.m), [frequency.m](../examples/frequency.m) et [nested.mdl](../examples/nested.mdl) permettent de reproduire les calculs suivants.

- Modèles linéaires réels à une entrée et une sortie, jusqu’à 16 états pour `ss`. Utilisez `ssdata` pour extraire les matrices, `tf` pour la conversion et `c2d` pour le maintien d’ordre zéro par exponentielle matricielle. Combinez les systèmes avec `series` et `feedback`. `lsim` accepte un état initial et renvoie la trajectoire des états en troisième sortie.
- `pid` parallèle, `freqresp`, `bode` et `nyquist`. Les fréquences sont en rad/s. Les sorties de Bode donnent le gain linéaire et la phase en degrés, le tracé affiche le gain en dB. Les réponses fréquentielles SISO ont la taille 1 × 1 × N. La branche négative du tracé de Nyquist est le conjugué de la branche positive.
- Blocs `UnitDelay`, `ZeroOrderHold`, intégrateurs, transferts, états et PID. Aux instants discrets, les sorties sont calculées avant la mise à jour simultanée des mémoires. Les périodes doivent être des multiples entiers du pas de base, avec décalage nul. Une période héritée de −1 utilise le pas de base. La transition de cadence simple maintient la valeur à la période de sortie explicite. Le moteur ne reproduit pas l’ordonnancement multitâche. Pour les PID discrets parallèles, l’intégrale et le filtre admettent séparément Euler avant, Euler arrière ou la méthode trapézoïdale.
- Sous-systèmes virtuels imbriqués jusqu’à 16 niveaux, raccordés par numéro de port. Utilisez les paramètres `In:nom` pour distinguer les entrées. Sans Scope ni Outport, les sondes automatiques exposent des signaux internes. Les références à d’autres modèles, les sous-systèmes conditionnels et les boucles algébriques générales dépassent cette couverture.
- Circuits électriques Simscape compatibles à plat, avec une source de tension ou de courant continue ou commandée, une référence électrique, des composants R, L et C, des capteurs de courant ou de tension et des convertisseurs de signaux physiques. Le moteur résout les équations nodales par Euler arrière à pas fixe ou avec subdivisions adaptatives. Vérifiez la convergence en réduisant le pas. Les paramètres du solveur d’origine, les autres domaines physiques et les machines électriques ne sont pas reproduits.
- Courbes FIG compatibles avec marqueurs simples, épaisseur de trait et axes logarithmiques ou inversés. Les objets opaques, les classes graphiques arbitraires et les callbacks ne sont pas reconstruits.

Les tests `core/tests/dynamics.rs` et `test/science.py` couvrent des réponses analytiques et des comparaisons numériques indépendantes. Les sections par version ci-dessous décrivent les étapes antérieures.

## Paramètres de simulation en version 0.10.1

Les champs des blocs scalaires acceptent des constantes finies, un nom simple, son opposé ou un nombre multiplié ou divisé par un nom, tels que `-A`, `2*K` et `1/C`. Les valeurs sont demandées dans le panneau et ne sont pas écrites dans le fichier. En ligne de commande, ajoutez chaque paramètre après les trois arguments numériques, par exemple `mfv-core simulate circuit.slx 5 0.01 1 R=2 C=0.25 V0=0 VF=1 stepTime=0.5`. Ces valeurs illustrent un scénario de test. Les vecteurs de coefficients de TransferFcn restent numériques. Les expressions MATLAB générales et les initialisations du workspace ne sont pas exécutées.

## Simulation continue en version 0.10.0

Dans VS Code, ouvrez [feedback.mdl](../examples/feedback.mdl) et cliquez sur **Simuler**. La commande équivalente depuis la racine est `core/target/release/mfv-core simulate examples/feedback.mdl 5 0.01 1`. Les paramètres sont la durée, le pas et la valeur constante commune aux entrées Inport. Sans arguments, le programme en ligne de commande utilise 10 s, 0,01 s et 1 pour le premier système. La sortie JSON contient les temps, les signaux par oscilloscope et par port, ainsi que le nombre d’états.

- Portée du calcul. Un système à la fois, sans expansion des références, des masques ou des sous-systèmes. Entrées réelles scalaires, paramètres littéraux et vecteurs de coefficients ordonnés par puissances décroissantes. Les signaux acceptés passent par Constant, Inport, Clock, Step, Sin, Gain, Sum, Add, Integrator, TransferFcn, Scope, Outport ou Terminator.
- Intégration. Les fonctions de transfert propres d’ordre 0 à 16 utilisent une réalisation compagnon à état initial nul. Les intégrateurs acceptent une condition initiale numérique. Le tri topologique exclut les dépendances sans transmission directe. Les boucles algébriques, entrées manquantes et sources multiples sur le même port sont refusées. RK4 fractionne les intervalles aux instants des échelons et conserve l’échantillon final. Le pas demandé gouverne le calcul indépendamment de la configuration du modèle. Diminuez-le pour vérifier la convergence, notamment avec des dynamiques rapides.
- Bornes. 256 blocs, 1 024 connexions, 20 000 pas, 16 signaux. Calcul isolé de la session de scripts. Les modèles physiques et discrets sont limités aux cas décrits plus haut. Les expressions de paramètres générales, les événements arbitraires et les réglages propres aux bibliothèques externes restent hors périmètre. Certaines options absentes ou non lues peuvent entraîner des différences. Aucun callback du modèle n’est évalué.
- Scripts. [control.m](../examples/control.m) utilise `tf(num,den)` sous forme de structure, `feedback(G,H[,signe])`, `dcgain(G)`, `step(G,t)`, `impulse(G,t)`, `lsim(G,u,t)` et `filter(b,a,x)`. Les trois réponses temporelles rendent `[y,t]` ou une courbe lorsqu’elles sont utilisées seules. Temps croissants à partir de zéro, intégration RK4 entre les échantillons, interpolation linéaire de la commande. Pas d’impulsion avec terme direct. Le filtre numérique part du repos. Ces signatures couvrent une partie des usages de commande et de traitement du signal.
- Fichiers FIG. Lecture sélective des métadonnées HG accessibles, colonnes Y avec X commun ou par colonne, axes et titres simples, noms de série, couleurs RVB, tirets, tiges, escaliers, aires, contours et maillages. Les propriétés opaques ne sont pas interprétées. L’affichage sépare encore les séries et peut différer des axes et styles enregistrés.
- Vérification. Les [tests du solveur](../core/tests/simulation.rs) comparent la boucle à une réponse analytique et contrôlent les erreurs. Les [comparaisons SciPy](../test/science.py) couvrent aussi un SLX synthétique d’ordre deux avec terme direct, les réponses temporelles et un filtre récursif. Les tests de la galerie exercent le curseur, le zoom et la sélection de voies. Une comparaison directe à MATLAB et Simulink propriétaires reste à faire.

## Calcul et données en version 0.9.0

- Matrices finies jusqu’à 256 × 256. `eig` renvoie les valeurs et, sur demande, les vecteurs propres. Une base dégénérée peut être refusée. `svd` renvoie les valeurs singulières ou les facteurs, avec option `'econ'`. `rank` et `pinv` acceptent une tolérance absolue. `det`, `diag` et `norm(A,'fro')` complètent ces opérations. Pas de calcul creux ni de problème généralisé.
- `integral(f,a,b)` traite des valeurs scalaires réelles ou complexes sur un intervalle fini par quadrature adaptative. `fzero(f,x0)` cherche un changement de signe, puis procède par dichotomie. Deux bornes peuvent être fournies. `[t,y]=ode45(f,tspan,y0)` traite les problèmes non raides par Dormand-Prince 5(4), avec tolérances absolue 1e-10 et relative 1e-8, jusqu’à 256 composantes et 12 000 essais de pas. La grille de sortie et les tolérances diffèrent de MATLAB. Les événements et options de solveur ne sont pas implémentés.
- Les tableaux numériques de 2 à 16 dimensions peuvent être créés, découpés, modifiés et échangés en MAT Level 5. Utiliser `reshape`, `zeros`, `ones`, `cat(3,A,B)`, `size`, `ndims`, `squeeze`, `A(:,:,2)`. Les calculs matriciels s’appliquent aux pages extraites. Les tableaux de structures 2D acceptent la construction par cellules, l’indexation, la mise à jour par champ et l’extension linéaire en ligne.
- En CLI, `mfv-core run calcul.m --load entree.xlsx --save sortie.csv --variable result` lit la matrice dans `data` et exporte `result`. Dans VS Code, importer ou exporter par la palette. Le CSV est numérique UTF-8 sans en-tête, séparé par virgule, tabulation ou point-virgule. Les cellules vides internes deviennent NaN. XLSX utilise la première feuille en lecture et une feuille numérique en écriture. L’export Excel exige des valeurs réelles finies. Pas de recalcul des formules ni de préservation des styles.
- `mfv-core check exemple.m` effectue une analyse structurelle. L’éditeur utilise ce même analyseur pour proposer les variables et signaler certains délimiteurs, blocs ou affectations incomplets. Les diagnostics ne constituent pas une validation complète du langage.

### Visualisations

Le panneau de figures ne charge aucune bibliothèque distante. La grille `subplot` accepte jusqu'à huit emplacements. `plot`, `scatter`, `stem`, `bar`, `stairs`, `area`, `histogram` utilisent des vecteurs. `surf`, `mesh`, `imagesc`, `heatmap` et `contour` utilisent une grille de 10 000 points maximum. Les contours utilisent dix niveaux et une grille uniforme. `plot3` et `scatter3` utilisent trois vecteurs. Les vues 3D ont des axes normalisés indépendamment, un tri des facettes par profondeur moyenne et des contrôles de rotation, de zoom et de déplacement. Les matériaux et éclairages MATLAB ne sont pas reproduits.

`mfv-core figure fichier.fig` lit les séries numériques accessibles dans les structures `hgS_*` (jusqu'à 32 séries), en ignorant les callbacks. Styles, légendes, groupement des axes, objets opaques et figures récentes sans cet arbre peuvent manquer. `mfv-core diagram fichier.slx` ou `mfv-core diagram fichier.mdl` renvoie les blocs et liaisons. Le lecteur traite les systèmes XML intégrés ou séparés et un sous-ensemble des MDL texte UTF-8. Il simplifie le tracé des branches et des ports. La commande de lecture ne lance aucun calcul. La simulation est disponible séparément depuis la version 0.10.0.

## Formats

| Fonction | Périmètre |
|---|---|
| MAT v4 | Stockages IEEE little et big endian. Matrices numériques réelles et complexes, métadonnées partielles des autres tableaux. |
| MAT Level 5 | Lecture v6 et v7, éléments compacts et blocs zlib. Matrices numériques réelles et complexes, masques logiques conservés, texte sur une ligne, cellules et structures scalaires jusqu'à 16 niveaux. Un champ illisible exclut le conteneur entier de l'import. Les entiers 64 bits au-delà de ±2⁵³ sont écartés. |
| MAT v7.3 | [hdf5-pure](https://github.com/CramBL/hdf5-pure) lit les jeux numériques à la racine, simples, doubles, logiques et entiers jusqu'à 32 bits. Les nombres complexes simples et doubles sont lus avec les deux champs HDF5 `real` et `imag`. Les dimensions HDF5 sont inversées pour retrouver celles de MATLAB. Les groupes, références, attributs complexes et anciens layouts demandent un traitement distinct. |
| Export | Nouvelle représentation Level 5 sans compression. Les matrices sont écrites en double. Les champs et cellules sont sérialisés récursivement, le texte en UTF-8. Aucun type ou champ exclu de l'import ne sera restauré par un export. Choisir un autre nom que le fichier source. |
| Live Script | L'archive ZIP reste en mémoire. Seul le texte des paragraphes de style `code` dans `matlab/document.xml` est extrait. Pas de rendu des contrôles, de réécriture du MLX ou d'exécution à l'ouverture. Voir les [formats décrits par MathWorks](https://www.mathworks.com/help/matlab/matlab_prog/file-format-for-live-scripts.html). |

Les limites du moteur sont de 32 Mio en entrée, 64 Mio de blocs MAT zlib décompressés, 8 Mio pour le XML du Live Script, 1 million d'éléments par matrice, 2 millions par session, 256 variables, 256 champs par structure, 16 384 cellules par tableau, 512 lignes pour la résolution carrée et 10 000 tours par boucle. Les courbes acceptent jusqu'à 20 000 points finis et 8 figures par appel. Au-delà de 10 secondes de calcul dans VS Code, le worker est arrêté et son espace de travail perdu. L'extension réserve l'exécution aux dossiers de confiance.

## Vérification locale

Depuis la racine, avec Rust stable, Node 24 et un Python disposant de NumPy, SciPy, openpyxl et h5py, exécuter les commandes suivantes.

```sh
rustup target add wasm32-unknown-unknown
cd core
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cd ..
core/target/release/mfv-core run examples/signal.m --save sortie.mat
core/target/release/mfv-core inspect sortie.mat
python test/interop.py
python test/science.py
cd extension
npm ci
npm test
npm run package
```

La commande `run` accepte aussi `--load entree.mat` et refuse d'écraser une sortie existante. Pour lire un Live Script, exécuter `mfv-core extract cours.mlx`. Pour tester les commandes VS Code, indiquer le dossier `extension` comme `--extensionDevelopmentPath` et le chemin absolu de [test/vscode.cjs](../extension/test/vscode.cjs) comme `--extensionTestsPath`, dans un profil de test isolé.

### Vérifications 0.9.1

Le [test de la galerie](../extension/test/viewer.cjs) exécute les scripts [figures.m](../examples/figures.m) et [charts.m](../examples/charts.m) dans le moteur WebAssembly. Il vérifie la rotation, le déplacement, le zoom, le retour au cadrage initial, la synchronisation, la lecture de coordonnées et le retour depuis une figure agrandie. Il contrôle aussi le changement de thème et la disposition dans un volet de 375 pixels. Depuis `extension`, après compilation, lancez `node test/viewer.cjs` avec Playwright et Chrome disponibles. Pour produire les aperçus locaux, définissez `MFV_PREVIEW` sur un chemin se terminant par `figures.png` dans un dossier vide.

### Vérifications 0.9.0

- Les [tests scientifiques](../test/science.py) confrontent les résultats à NumPy, aux solutions analytiques, à SciPy et à openpyxl. Ils incluent un SLX et un FIG synthétiques.
- Les [tests du panneau](../extension/test/viewer.cjs) utilisent Playwright et Chrome sans fenêtre. Depuis `extension`, après compilation et avec Playwright disponible, lancer `node test/viewer.cjs` en ajoutant éventuellement des chemins FIG et SLX. Les [tests VS Code](../extension/test/vscode.cjs) contrôlent aussi les onglets, les suggestions et les diagnostics.
- Ces essais vérifient les comportements décrits ici. La compatibilité avec tous les scripts, les toolboxes et les modèles Simulink n'est pas établie.

### Vérifications 0.8.0

- [Scénarios Rust](../core/tests/filter.rs) et [exemple](../examples/filter.m) pour les masques, la recherche d'indices, les fonctions anonymes, les branches et les boucles. Le scénario vérifie aussi la lecture après export d'un masque dans une cellule et une structure.
- Dix comparaisons supplémentaires avec NumPy et SciPy contrôlent les valeurs, l'ordre des indices et les classes logiques MAT. Les tests Node exécutent le même script dans le worker WebAssembly.
- [Contrôle du paquet](../test/check_vsix.py) après compilation avec `python test/check_vsix.py 0.8.0` depuis la racine.

### Vérifications 0.7.0 du 14 décembre 2026

- Windows, Rust 1.100.1 et Node 24. Les 15 tests Rust et les 3 tests Node passent. Le lancement du VSIX décompressé dans un profil de test VS Code vérifie les sections, sélections, courbes et appels de fonctions locales et voisines.
- [Comparaisons indépendantes](../test/interop.py) avec NumPy, SciPy et h5py. Les 168 comparaisons réelles et 72 comparaisons complexes et spectrales passent avec une tolérance absolue et relative de 1e-10 pour les calculs. Le test vérifie aussi les champs imbriqués dans des cellules et les valeurs complexes de fichiers HDF5 compressés en simple et double précision.
- Dans le corpus de SciPy 1.18.1, 93 fichiers sur 93 fournissent un inventaire et 60 contiennent au moins une variable importée, réexportée et comparée. Les 33 autres fournissent uniquement des métadonnées. Les essais ne couvrent pas tous les fichiers produits par MATLAB.
- [Signal complexe](../examples/spectrum.m) à 5 Hz. Le pic est à 5 Hz et la norme du résidu après reconstruction est inférieure à 1e-12. [Projet avec fonction séparée](../examples/measure.m) vérifié avec [bandPower.m](../examples/bandPower.m).

### Référence historique 0.6.0 du 14 décembre 2026

- [Rust Anything](https://github.com/erkamyaman/rust-anything) 6.0.0 a analysé les six modules TypeScript de la révision `2c12a1f`. Les cinq modules liés à l'interface et aux processus restent en TypeScript. Le décodage des trames MFV a été isolé en Rust. Le [rejeu différentiel](../legacy/test/differential.cjs) utilise directement le parseur Git de référence et le module compilé. Sur 379 découpages, 339 donnent le même résultat et 40 corrigent une coupure UTF-8 ou de délimiteur. Le test suppose un historique Git complet. Aucun score de parité MATLAB ne découle de cette analyse.
- [Interopérabilité](../test/interop.py) avec SciPy 1.18.1, NumPy 2.5.5 et h5py 3.16.0 sur Windows. Les 168 comparaisons numériques couvrent 24 paires de matrices. Sur les 93 fichiers `test*.mat` de SciPy, le lecteur renvoie un inventaire pour 93 et réexporte des valeurs vérifiées pour 22. Les autres inventaires comprennent notamment des structures, tableaux complexes et chaînes. Le fichier historique `testhdf5_7.4_GLNX86.mat` permet de voir le nom et les dimensions uniquement. Une matrice HDF5 compressée produite par h5py a été importée séparément.
- Extraction contrôlée sur [numericalErrors.mlx](https://github.com/MathWorks-Teaching-Resources/Computational-Fluid-Dynamics/blob/HEAD/FiniteDifferenceMethods/numericalErrors.mlx) et refus explicite d'un document sans code. Le code extrait peut nécessiter un autre moteur.
- Aucun test de cette version sous MATLAB propriétaire. Les comparaisons numériques n'établissent ni une compatibilité générale ni une fidélité bit à bit.
