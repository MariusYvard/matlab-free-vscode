# Audit d’architecture de la 0.60.0

| Mesure locale | [0.59](architecture-059.md) | [0.60](https://github.com/MariusYvard/matlab-free-vscode/tree/86f89ef62de79e810838e0b9ac15021322892415) |
|---|---:|---:|
| Modules distincts assemblés | 49 | 52 |
| Liens statiques entre modules | 96 | 104 |
| Cycles statiques | 0 | 0 |
| Identifiants des opérations | 36 | 36 |
| Extension minifiée, octets | 291 908 | 301 383 |

À la racine, `node test/bundles.cjs` reconstruit les assemblages mesurés. `python test/protocol.py` vérifie les identifiants Rust et TypeScript. Le worker mesure 6 020 octets sur ce contrôle et la vue 103 341. Les dépendances partagées entre assemblages restent Core, Repeat et SessionPolicy. Ce contrôle statique ne prouve pas l'absence de références conservées à l'exécution.

## De la mesure à l’enregistrement

```mermaid
flowchart LR
    A[Script ou modèle] --> B[Session VS Code]
    B --> C[Worker]
    C --> D[Rust natif ou WASM]
    D -->|traces et métadonnées| E[Webview]
    E --> F[Axes ou Scope]
    F -->|valeurs visibles| G[Measurements]
    G -->|texte CSV| H[SaveMeasurements]
    H -->|dialogue de destination| I[Nouveau fichier local]
```

La webview garde les échantillons, le cadrage et la référence dans la fenêtre courante. Elle calcule les écarts signés à la demande. Les limites verticales sont réutilisées tant que la fenêtre, les voies visibles et le mode restent identiques. Une comparaison exige une grille temporelle et des voies identiques. Aucun chemin d’écriture n’est fourni par la webview. Le module de sauvegarde vérifie la destination, ouvre en création exclusive et refuse un fichier existant. L’export est assemblé en mémoire avant envoi. Un très grand export peut demander de réduire la fenêtre.

## Moteur et instrumentation

Le [cache des produits](calcul-060.md) conserve les règles transactionnelles. L’interpolation cubique réside dans [un module numérique](../core/src/signal/interpolation.rs). Le [produit MAT](../extension/src/MatSparseProduct.ts) lit les colonnes en stockage creux. Cette opération sur fichier ne remplace pas l’exécution d’une classe MATLAB. [Les filtres et les réseaux](simulation-060.md) ont des contrôles séparés.

Le chemin portable réutilise deux vues courtes sur la mémoire WASM. Changer d’adresse, de longueur ou de tampon invalide la vue. Les réponses binaires reçues par l’hôte possèdent leur propre stockage. Le pilote natif garde un seul minuteur de requête par rafale, avec réarmement à 8,5 s. Le démarrage reste limité à 5 s. Le journal de récupération conserve ses plafonds de 1 024 requêtes et 32 Mio.

Le protocole normal MFV1 et le profil MFV2 conservent leurs formats. [Le banc de transport](../test/perf/transport060.cjs) lance le même exécutable avec deux options réservées au diagnostic, `--transport-8` puis `--transport-66`. En MFV3, chaque réponse commence par quatre durées u64 en nanosecondes, puis la longueur signée et les octets. L’écriture et la vidange du tampon de la réponse précédente sont rapportées avec un appel de retard pour éviter une seconde écriture. Une dernière requête clôt la série.

Les fichiers transport060.json associent les temps aux 600 appels par type, à la sortie binaire correspondante et à la taille reçue. Le banc alterne l’ordre, vérifie les octets des deux réponses et distingue la FFT de la lecture ultérieure. Les mesures sont en microsecondes, sauf le nombre de lectures et les octets. L’attente avant le premier octet inclut le client et l’ordonnanceur. Le temps de première lecture côté Node peut recouvrir l’écriture côté Rust. Les additionner surestimerait la latence. Ces essais n’isolent pas le seul réveil du système d’exploitation.

## Points à surveiller

Le Scope réunit encore rendu Canvas, navigation et comparaison dans le même module. Un découpage des transformations de coordonnées faciliterait les tests de très petites amplitudes. L’export CSV actuel n’est pas progressif. Les contrôles du studio et de la galerie doivent rester distincts des tests des solveurs. Les mesures d’une copie instrumentée de VS Code ne doivent pas être fusionnées avec le temps de rendu d’un paquet intact.
