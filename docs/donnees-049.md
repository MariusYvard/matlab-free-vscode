# Prévisualiser les grands MAT

Dans VS Code, ouvrir un MAT local de plus de 32 Mio avec la visionneuse MATLAB Free. L’opération est en lecture seule. La session et le fichier restent intacts. L’import complet conserve la limite de 32 Mio.

En niveau 5, le [lecteur](../extension/src/LargeMat.ts) reconnaît désormais les éléments miCOMPRESSED. Il examine au plus 16 blocs compressés et lit au plus 64 Kio par bloc pour en extraire un préfixe de 128 Kio maximum. Les dimensions et le nom peuvent rester visibles quand les colonnes nécessaires à l’aperçu ne sont pas disponibles. Une matrice complexe nécessite les deux plans. Un préfixe ne valide pas la fin du flux. Les blocs corrompus ou non lus sont comptés et le panneau signale un index partiel.

Le plafond global est de 2 Mio lus et 1 024 blocs examinés. Les aperçus numériques montrent jusqu’à 8 lignes et 6 colonnes. Les [tests de décompression](../extension/test/mat049.cjs) couvrent les blocs adjacents sans alignement, les flux corrompus, l’annulation et les plafonds.

Le [profil HDF5 v7.3](hdf-049.md) utilise un lecteur distinct. Les deux parcours évitent de charger la totalité du fichier.
