# Suivre un appel de fonction en 0.48.0

Ouvrir [debug048.m](../examples/debug048.m) dans un dossier de confiance puis lancer **MATLAB: Déboguer le script avec MATLAB Free**.

| Action | Résultat dans VS Code |
|---|---|
| F10 à la ligne 1 | Le script s’arrête sur l’appel, ligne 2. La variable x vaut 6. |
| F11 sur l’appel | Le débogueur s’arrête ligne 6. La pile affiche scale048 et le script appelant. Le cadre actif contient x et gain, de valeurs 6 et 7. |
| F10 dans la fonction | Ligne 7, product vaut 42. Sélectionner le script dans la pile pour retrouver ses propres variables. |
| Maj + F11 | Le script reprend ligne 3 avec y égal à 42. |
| F5 | La console affiche 42 et la session se termine. |

Un point d’arrêt à la ligne 7 permet aussi d’atteindre la fonction directement avec F5. Un point d’arrêt interne peut interrompre F10 ou Maj + F11. Si une fonction se termine par un autre appel, le débogueur remonte jusqu’à la prochaine instruction disponible.

## Périmètre du pas à pas

- L’appel doit occuper une seule ligne, par exemple `y = scale048(x, 7);`, avec des identifiants ASCII, une seule sortie et le point-virgule. Les paramètres sont des variables double numériques denses de dimension deux, réelles ou complexes et non vides, ou des littéraux numériques décimaux. Les matrices sont copiées par le protocole binaire du moteur.
- Les fonctions locales doivent se trouver à la fin du script. Le débogueur reconnaît aussi un fichier voisin portant le nom de la fonction et contenant une seule fonction avec un `end` explicite. Le moteur Rust doit demander cette dépendance pour que le débogueur puisse entrer dans le fichier. Les dossiers supplémentaires servent à la résolution ordinaire des appels et ne sont pas parcourus en pas à pas.
- Chaque cadre dispose de son espace Rust, de ses propres variables et de son état de boucle. Le débogueur accepte huit cadres simultanés en comptant le script, seize paramètres et 4 Mio de matrices d’entrée par appel. Il accepte les points d’arrêt dans seize fichiers voisins au maximum. Les [limites des boucles](debug-047.md) restent applicables.
- Les appels inclus dans une expression, les arguments calculés, les signatures variables, les fonctions avec retour anticipé et les appels non reconnus restent des étapes indivisibles. Un point d’arrêt interne ne se déclenche pas si l’appel reste indivisible. Le code peut continuer à fonctionner en exécution ordinaire.
- La sortie du cadre doit être une matrice double dense, non vide et transférable. Un type incompatible découvert en cours d’exécution provoque une erreur. Relancer avec F10 et sans point d’arrêt dans le corps pour laisser le moteur gérer entièrement la fonction. Aucun corps déjà parcouru n’est rejoué pour reconstituer sa sortie.
- Les modifications de code pendant une pause nécessitent un redémarrage. Cette prise en charge reste partielle pour les expressions dynamiques, les méthodes, les fonctions imbriquées au sens lexical, les variables partagées et les effets graphiques.

## Vérification

Dans le répertoire extension, après compilation, exécuter `node --test test/debugger.cjs`. Les [tests du protocole de débogage](../extension/test/debugger.cjs) emploient un vrai moteur avec une doublure de l’hôte VS Code. Ils couvrent les passages entre cadres, les valeurs complexes, le retour vers une boucle et les erreurs sans répétition des affichages.
