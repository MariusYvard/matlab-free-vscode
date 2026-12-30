# Guide du moteur · 0.68.0

1. Ouvrir [options068.m](../examples/options068.m) et exécuter le fichier entier pour inclure sa fonction locale. Les trois résultats ont 64, 32 et 16 colonnes. Modifier le pas en 3 pour observer le refus du validateur.
2. Exécuter [les conversions de filtres](../test/parity/signal068_cases.m). Comparer les vecteurs de coefficients r03 et r08, puis examiner les deux réponses single r21 et r22.
3. Ouvrir les exemples [bus](../examples/bus068.mdl) et [retour direct](../examples/loop068.mdl). Simuler huit secondes par pas de 0,125 seconde. Observer le retour retardé du premier et le changement instantané du second.
4. Ouvrir [le réseau thermique](../examples/thermal068.mdl). Simuler 0,05 seconde avec un pas de 0,00005 seconde. Inspecter ShieldK et IncidentW dans le Scope. Utiliser le bilan temporel pour interpoler les fronts d’un seuil situé entre le minimum et le maximum.
5. Pour contrôler le calcul, comparer les [mesures](performances-068.md) et consulter les [limites du solveur](simulation-068.md). La page locale de livraison contient les courbes issues des SLX de référence et les exports CSV.

[Options et classes](objets-068.md) · [Calcul](calcul-068.md) · [Audit](architecture-068.md) · [Couverture](couverture-068.md) · [Signatures](signatures-068.md) · [Comparatif](comparatif-068.md)
