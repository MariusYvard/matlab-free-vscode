# MATLAB Free 0.62.0

## Essayer la version

- Ouvrir [project062](../examples/project062) comme dossier de confiance. Exécuter le fichier principal et comparer les copies valeur aux alias modifiés. Les [objets](objets-062.md) restent en mémoire pendant la session. Leur export MAT est refusé.
- Exécuter [calcul062.m](../examples/calcul062.m). Le [guide numérique](calcul-062.md) décrit les produits par pages et les quinze opérations de matrice et de signal.
- Dans [joule062.mdl](../examples/joule062.mdl), examiner les branches et les sorties. Le [guide de simulation](simulation-062.md) précise la configuration temporelle et les hypothèses du modèle.
- Dans le Scope, **H** sélectionne le premier maximum de la première voie visible et **B** le premier minimum. Les flèches déplacent le curseur d’un échantillon, Page précédente et Page suivante d’un dixième de la fenêtre. Fin atteint le bord droit. Avec Maj et une référence A, le déplacement de A porte sur la série complète. M active les écarts et Échap les quitte. Les valeurs sont annoncées par une zone de statut du document.
- Dans une figure 3D, utiliser les crochets pour parcourir les échantillons, les touches de page pour les grands sauts, Fin pour le dernier point et Entrée pour poser une référence. Toutes les mesures utilisent les sommets originaux.

## Fonctions élémentaires

Le [script de référence](../test/parity/index062_cases.m) donne les arguments exacts. La [liste des cas](../extension/src/ReferenceExamples.ts) associe des exemples ou signatures à leurs références. La documentation s’ouvre uniquement sur clic. Aucun script ni nom de projet n’est transmis pour fournir le survol.

| Famille | Cas couverts par le moteur |
|---|---|
| Arithmétique | Opérateurs nommés sur matrices, signe et troncature des composantes réelles ou complexes, factorielle entière non négative. Au-delà de 170, la factorielle dépasse la capacité du double. |
| Puissances et logarithmes | Puissances de deux, logarithme binaire à une sortie, petites variations avec expm1 et log1p, racines réelles et puissances réelles. |
| Trigonométrie | sinpi et cospi, sécantes, cosécantes et cotangentes en radians ou degrés et leurs inverses. Fonctions hyperboliques et inverses dans le domaine réel. |
| Division | mod et rem gardent des conventions de signe différentes. Pour un diviseur nul, mod conserve le dividende, rem produit NaN. |
| Forme | isscalar, isvector, ismatrix, isrow et iscolumn. cat réunit des tableaux denses non vides sur des axes de 1 à 16 avec des dimensions compatibles. horzcat et vertcat en sont les formes horizontale et verticale. |

Ces opérations ne promettent pas toutes les conversions de types, la diffusion implicite nD générale ni toutes les branches complexes. Pour mod, rem, realpow, nthroot et pow2 à deux entrées, utiliser des formes identiques ou un scalaire. Les fonctions élémentaires supposent des doubles denses. Les contrôles de domaine provoquent une erreur avant validation de la transaction.

[Comparaison des six éditions](performances-062.md) · [Résultats par signature](signatures-062.md) · [Contrôle de couverture](couverture-062.md) · [Architecture](architecture-062.md) · [Historique](version-061.md)
