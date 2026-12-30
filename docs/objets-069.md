# Fonctions, objets et contrats · 0.69.0

## Résolution des options

[Le script de calibration](../examples/options069.m) déclare deux structures terminales. Dans un appel, les paires peuvent être entrelacées. La résolution d’un nom exact précède celle d’un préfixe non ambigu. Les champs sont uniques sur l’ensemble des structures, conformément au [contrat des arguments nommés](https://www.mathworks.com/help/matlab/matlab_prog/validate-name-value-arguments.html). La dernière occurrence remplace les précédentes. Les options omises sans défaut restent absentes. Le moteur conserve la limite de 256 champs et refuse les combinaisons avec arguments répétés ou positionnels facultatifs.

Le parseur enregistre le groupe de chaque champ. Une fois toutes les fonctions locales lues, il vérifie qu’un validateur personnalisé existe, prend un argument et ne déclare aucune sortie. Cela autorise les déclarations placées après leur utilisation sans exécuter du code lors de la déclaration. L’appel normal lie la valeur, vérifie les contraintes dans l’ordre et transmet une erreur contextualisée. La même voie couvre les arguments de sortie effectivement demandés.

Le [premier essai de compilation](https://github.com/MariusYvard/matlab-free-vscode/actions/runs/52760807378) a révélé un report indu de l’erreur lorsque la fonction n’était jamais appelée. Le test historique `malformed_declarations_fail_before_body` reste inchangé. La résolution préalable et le garde au moment de l’appel coexistent.

## Preuves et limites

- [Tests des options](../core/tests/options069.rs) et [contrats historiques](../core/tests/runtime067.rs) couvrent les défauts, les doublons, les groupes invalides, le rejet d’un pas hors plage et la validation de sortie.
- [Comparateur](../test/parity/options069.py) vérifie séparément dimensions, classe et 112 valeurs en double dans trois tableaux, avec MATLAB et une expression indépendante.
- Le [projet 0.67](../examples/project067/main067.m) reste un témoin des classes et des fonctions. La nouvelle logique de groupes ne généralise pas le polymorphisme, les hiérarchies multiples, les accesseurs ni les tableaux hétérogènes.
- Les validateurs définis par l’utilisateur dans les déclarations de propriétés, les validateurs à arguments additionnels et l’import automatique de toutes les propriétés d’une classe restent hors périmètre. Aucun changement de format d’instantané n’est introduit.
