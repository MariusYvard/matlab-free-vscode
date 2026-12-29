# Couverture observée et corpus de projets

Les [37 214 entrées de 142 rubriques](couverture-065.md) et les 18 427 noms de la base historique sont conservés pour une comparaison stable. Les [sondes simples](../test/parity/probe062.cjs) ont obtenu une affectation pour 389 noms sur le WASM du paquet portable. La [grille différentielle](signatures-066.md) compte 240 noms avec au moins une correspondance MATLAB. Les ensembles ne s’additionnent pas. Ces mesures n’estiment aucun taux global de compatibilité MathWorks.

| Niveau | Preuve |
|---|---|
| C0 | Entrée de catalogue. |
| C1 | Identifiant détecté ou appel reconnu. |
| C2 | Implémentation de la forme demandée dans le moteur. |
| C3 | Cas exercé par des tests locaux, sur le périmètre indiqué. |
| C4 | Appel comparé à la référence réelle avec contrôle du résultat. |
| C5 | Limites et comportement éprouvés en projet. Aucun C5 global attribué. |

## Projets publics

[1 000 projets](../test/corpus/index066.json) étiquetés MIT par GitHub avec révision et empreinte du fichier de licence. Le [collecteur](../test/corpus/scan066.py) traite les archives en mémoire, sans les installer. Le choix de petits dépôts ayant au moins une étoile introduit un biais. La séparation script, fonction et classe est lexicale. Le [résumé](benchmark-corpus-066.json.gz) dénombre 30 459 fichiers .m, dont 5 943 scripts. La déduplication par contenu laisse 5 804 scripts, 20 628 fichiers de fonctions et 1 231 de classes. La fréquence lexicale peut inclure des indexations.

Le premier passage a vérifié 861 des 863 archives contenant les scripts distincts. Le rejeu du candidat a récupéré les 124 archives des scripts admissibles aux mêmes révisions. Deux ont été écartées lors du contrôle de licence. Sur 5 804 scripts distincts, 5 385 sont hors du protocole d’isolation, dont 8 pour la licence. Les 419 restants issus de 124 dépôts ont été évalués dans une instance WebAssembly indépendante sans import et sans accès à un projet. Les restrictions portent notamment sur les fichiers externes, les définitions embarquées et les constructions de contrôle. Les exclusions restent dans le dénominateur initial.

| Observation | 0.65 R3 | 0.66 R2 |
|---|---:|---:|
| Scripts essayés | 419 | 419 |
| Variables non vides ou tracés | 63 | 63 |
| Dépôts avec au moins un tel script | 16 | 16 |
| Sorties textuelles seules | 2 | 2 |

Ces sorties n’ont pas été comparées à MATLAB. Le banc ne mesure ni les projets complets ni les taux d’exécution par difficulté. La cible de 15 000 scripts distincts reste ouverte.
