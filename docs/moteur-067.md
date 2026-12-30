# Fonctions et objets MATLAB en 0.67.0

## Reproduire le parcours

Ouvrir le dossier [project067](../examples/project067) dans VS Code. Exécuter [main067.m](../examples/project067/main067.m) puis [weights067.m](../examples/project067/weights067.m). La matrice `series` contient 256 lignes et huit colonnes. La matrice `groups` contient 32 lignes et quatre colonnes.

| Colonnes | Calcul | Comportement exercé |
|---|---|---|
| series 1 à 3 | Calibration par [readout067](../examples/project067/readout067.m) | Gain converti en single, biais calculé à partir du gain converti ou fourni par l’appelant, sortie single |
| series 4 et 5 | Lectures de [Probe067](../examples/project067/Probe067.m) | Deux noms désignent la même instance handle. La méthode reçoit une pondération facultative |
| series 6 et 7 | Aiguillage par [route067](../examples/project067/route067.m) | Cas groupés dans des cellules, branche par défaut, seconde sortie facultative |
| series 8 | Cumul après les deux lectures | Les mutations sont visibles depuis les deux références |
| groups 1 à 4 | Somme par [weighted067](../examples/project067/weighted067.m) | Zéro à trois paires gain, lecture. Le groupe vide produit une cellule 1 × 0 par paramètre |

La dernière ligne de `series` utilise un échantillon de 8 et le mode 1. La composante aiguillée vaut −8, le résidu 16. La dernière ligne de `groups` commence à 2. Pour tester la reprise, exécuter `alias.Gain=7; z=readout067(2,-1);` comme un seul script. La seconde affectation doit échouer. La valeur de `sensor.Gain` doit retrouver son état antérieur. Cette atomicité est une garantie propre à la session MATLAB Free.

## Exécution et architecture

```mermaid
flowchart TD
    A[Script, fichier de projet ou méthode] --> B[Lecture de la signature et des blocs]
    B --> C[Création du cadre local]
    C --> D[Conversion, dimensions et validateurs]
    D --> E[Expressions et corps de fonction]
    E --> F[Validation des sorties demandées]
    F --> G[Retour au cadre appelant]
    G --> H[Validation de la transaction de session]
    D -->|erreur| I[Retour arrière]
    E -->|erreur| I
    F -->|erreur| I
    J[Déclaration de propriété] --> K[Contrat commun]
    K --> D
    K --> F
    K --> L[Initialisation, lecture dépendante et écriture]
```

- [arguments.rs](../core/src/script/arguments.rs) conserve les intervalles de jetons des expressions par défaut. Leur lecture ne provoque aucun appel utilisateur lors de la déclaration. Une valeur fournie évite de calculer sa valeur de remplacement. Le nombre d’arguments fourni reste disponible via `nargin`.
- [validation.rs](../core/src/script/validation.rs) regroupe la conversion, les dimensions sur deux axes et les validateurs. Un contrat est partagé entre les copies d’une fonction. Les entrées répétées sont regroupées par position et validées élément par élément. Les dimensions des propriétés restent strictes. Pour les arguments numériques denses, le moteur sait réorienter un vecteur sans conjugaison et étendre un scalaire.
- [functions.rs](../core/src/script/functions.rs) gère les cadres d’appel et les sorties. Un retour anticipé passe par la validation des sorties demandées. Les cellules de `varargout` sont consommées dans l’ordre après les sorties fixes. Un manque de sorties fait échouer la transaction.
- [switch.rs](../core/src/script/switch.rs) calcule une fois le sélecteur. Les étiquettes sont évaluées dans l’ordre jusqu’à la première correspondance. Les branches suivantes sont parcourues structurellement sans exécuter leur code. Les objets scalaires peuvent déléguer la comparaison à `eq`.
- Le protocole du worker et le format des instantanés ne changent pas. Les références partagées sont contrôlées après redémarrage puis après restauration explicite. Le moteur, les validateurs et les tests Rust restent communs à WASM et au natif.
- [CompatibilityScan.ts](../extension/src/CompatibilityScan.ts) distingue les dimensions de déclaration des appels, signale les attributs ou déclarations nom-valeur non pris en charge et continue de vérifier les appels dans les défauts. C’est une analyse lexicale.

## Limites à connaître

Les déclarations prises en charge suivent l’ordre de la signature, avec un bloc par catégorie. Les types numériques concernés sont double, single et les conversions logiques denses sur deux axes. Les noms de classe sont contrôlés par identité de type. Les conversions implicites générales entre classes, les dimensions symboliques ou supérieures à deux dans la déclaration, les groupes de sorties répétées et les validateurs personnalisés ne sont pas couverts. Les bornes de comparaison sont des littéraux. Les noms d’options pointés restent hors périmètre.

La limite est de 64 sorties par affectation multiple et de 16 384 cellules sur deux axes. La croissance porte sur les écritures entre accolades. Les plages descendantes avec pas positif et les plages montantes avec pas négatif produisent une ligne vide. Le pas nul reste une erreur. La prise en charge de `switch` ne généralise pas toutes les conversions des objets ou des tableaux de chaînes. Le débogueur ligne par ligne et l’exécution intégrale d’un script ont des chemins distincts.

## Méthode de vérification

Depuis `core`, exécuter `cargo test --locked --test runtime067 --test switch067 --test varargout067`. Depuis `extension`, après compilation, exécuter `npm run test:engines`. Le contrôle autonome `node extension/test/objects061.cjs extension/out - 067` depuis la racine compare les résultats à un calcul JavaScript indépendant. Avec le chemin du JSON produit par [runtime067.m](../test/parity/runtime067.m) à la place du tiret, il compare aussi les valeurs MATLAB exportées en hexadécimal, les dimensions, les types ciblés et les décisions de rejet. Les différences de signe du zéro sont comptées séparément.

Les 21 essais négatifs sont suivis d’une comparaison octet par octet du point de reprise. Les identifiants d’erreur MATLAB sont consignés. Les tests comparent la décision d’accepter ou de refuser. Les identifiants, les textes et les avertissements ne sont pas déclarés équivalents. Les mesures de ce projet restent distinctes des expressions scientifiques du catalogue.

Les exemples s’appuient sur les descriptions publiques MathWorks de [arguments](https://www.mathworks.com/help/matlab/ref/arguments.html), des [arguments répétés](https://www.mathworks.com/help/matlab/matlab_prog/validate-repeating-arguments.html), de [switch](https://www.mathworks.com/help/matlab/ref/switch.html), de [varargout](https://www.mathworks.com/help/matlab/ref/varargout.html) et de [cell](https://www.mathworks.com/help/matlab/ref/cell.html). Aucun code MathWorks ni nouvelle bibliothèque d’exécution n’est incorporé.
