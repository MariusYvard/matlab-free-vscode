# Objets, mutations et reprise · 0.71.0

Le [contrat des classes de la 0.70](objets-070.md) reste le point de départ. Le mécanisme de préparation des appels ne capture ni objet, ni référence de classe, ni fermeture. Le répartiteur courant consulte les méthodes avant d’appliquer la spécialisation des tableaux entiers. Une session de projet poursuit la résolution des fonctions du projet. Les déclarations héritées et les droits d’accès restent vérifiables avec [reflect070.m](../examples/project070/reflect070.m).

## Contrôles de compatibilité

- [Objets et redémarrage](../extension/test/objects061.cjs) exerce les opérations de projet dans les workers et contrôle la reprise. Un repli observé en mode automatique ne qualifie pas le moteur natif.
- [Chargement des graphes](../core/src/checkpoint/objects.rs) distingue les préfixes MFVS0003 et MFVS0004. [Le lecteur historique](../core/src/checkpoint.rs) conserve MFVS0002. Les plans préparés restent transitoires. Aucun nouveau format d’instantané n’est introduit.
- [Les tests entiers](../core/tests/integers070.rs) préservent les formes et classes dans les fichiers MAT et dans les instantanés. [Les trames de télémétrie](../core/tests/bits071.rs) ajoutent un aller-retour MAT après modification de bits.

L’héritage multiple généralisé, les métaclasses dynamiques et les tableaux hétérogènes ne sont pas qualifiés. Les essais ne démontrent ni la lecture de tout fichier MAT 7.3 ni la restauration universelle de tous les objets MATLAB. La sauvegarde en clair reste à protéger comme le fichier de travail.

## Reprise d’un volume sans objet

La première candidate et la 0.70 refusaient l’instantané d’un espace ne contenant qu’un tableau 3D logique ou double et des scalaires double. La voie MAT interne est limitée aux matrices. L’autre sérialiseur écrivait déjà les dimensions mais ne signalait aucun objet nécessitant sa trame. Après 1 024 écritures, l’opération suivante pouvait donc provoquer une reprise automatique en WebAssembly.

La [seconde révision du sérialiseur](../core/src/checkpoint/objects.rs) sélectionne MFVS0004 pour ce cas. Le choix intervient après l’écriture des variables et conserve le format antérieur des graphes mixtes déjà admis. La restauration exige toujours la réémission canonique des mêmes octets. Les [essais de reprise](../core/src/checkpoint.rs) comparent les octets et les valeurs des volumes 2 × 3 × 2. Les plafonds du journal et du format restent applicables.

La résolution des fichiers de projet précède également les entrées géométriques intégrées, y compris ellipke et polyshape. Le [test de priorité](../core/tests/review071.rs) répète quatre fois chaque appel redéfini.

Sur les deux VSIX Windows, le contrôle journal-control.json suit les écritures 1 024, 1 025 et 1 101. Avec un tenseur logique ou double seul en plus du scalaire, les deux derniers contrôles passent en WebAssembly dans la 0.70. Les quatre séries restent natives en 0.71. Les deux témoins sont un tenseur simple et un tenseur double accompagné d’un entier. La [sonde des bandes](bandes-071.md) expose un autre cas de repli sur matrices réelles dans les deux versions.
