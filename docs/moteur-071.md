# MATLAB Free 0.71.0 · Guide d’essai hors ligne

Dans Extensions, utiliser **Installer à partir d’un VSIX**. Choisir le paquet correspondant à l’architecture de VS Code. Le fichier sans suffixe cible WebAssembly SIMD. Les autres paquets permettent de sélectionner le moteur natif, le moteur portable ou la sélection automatique. Vérifier le moteur réellement sélectionné dans la sortie de l’extension avant une mesure. Conserver une copie de ses fichiers originaux.

## Décoder des trames

Ouvrir [telemetry071.m](../examples/telemetry071.m). Lancer le fichier, puis examiner `channels`, `alarms` et `ack` dans les variables. Les trames 130 et 255 ont le huitième bit à 1. Après acquittement, elles valent 2 et 127. Les trois bits de poids faible ne changent pas.

| Besoin | Commande | Résultat |
|---|---|---|
| Lire les huit bits depuis le poids fort | `bitget(uint8(129),8:-1:1)` | 1 0 0 0 0 0 0 1 |
| Modifier le signe | `bitset(int8(0),8)` | −128 |
| Conserver le signe en décalant | `bitshift(int8(-128),-2)` | −32 |
| Inverser les bits sous une largeur déclarée | `bitcmp(0,'int8')` | −1 en double |
| Trier et retrouver les trames | `[a,i]=sort(uint8([3 1 2]))` | a reste uint8, i contient 2 3 1 en double |

Les opérations [bitand](https://www.mathworks.com/help/matlab/ref/bitand.html), bitor et bitxor acceptent des dimensions compatibles. [bitget](https://www.mathworks.com/help/matlab/ref/bitget.html), [bitset](https://www.mathworks.com/help/matlab/ref/bitset.html) et [bitshift](https://www.mathworks.com/help/matlab/ref/bitshift.html) utilisent ici des arguments de même forme ou scalaires. La première position vaut 1. Les classes de stockage entier sont limitées à 8, 16 et 32 bits. Pour les doubles, le mot implicite non signé de 64 bits ne supprime pas la limite de précision du double. Ne pas utiliser ce chemin pour conserver exactement tous les entiers de 64 bits.

## Mesurer une région

Exécuter `imagesc([1 2 3;4 5 6])`, puis placer le focus sur la matrice. Taper Début, Entrée, flèche droite, flèche bas. La zone 2 × 2 contient 1, 4, 2 et 5. La moyenne affichée vaut 3. CSV exporte les coordonnées globales à partir de 1 et les échantillons par colonne. Échap libère la zone et rétablit l’export intégral. Les statistiques ignorent les valeurs non finies. Le fichier exporté conserve les valeurs sources.

## Essayer les modèles

Le [guide de simulation](simulation-071.md) indique les durées, les pas et les signaux attendus pour [les deux horloges](../examples/rates071.mdl) et [les excitations électrothermiques](../examples/joule071.mdl). Pour juger de la précision, ouvrir le laboratoire de la livraison puis sélectionner la grandeur et l’instant. Les références ne couvrent que les modèles indiqués.

Voir les [limites numériques](calcul-071.md), les [classes](objets-071.md) et le [bilan de qualification](version-071.md).
