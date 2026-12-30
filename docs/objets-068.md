# Fonctions, classes et options · 0.68.0

[Le script de calibration](../examples/options068.m) exerce trois appels sur le même vecteur. Le premier omet les options. Le second fournit Gain, Mode et Stride sous la forme nom=valeur. Le troisième passe des paires et redéfinit Gain. Les sorties attendues ont respectivement 64, 32 et 16 éléments.

```matlab
function y = amplify(x,opts)
arguments
    x (1,:) double {mustBeFinite}
    opts.Gain (1,1) double {mustBeMember(opts.Gain,[1 2 4])} = 1
end
y = x * opts.Gain;
end
```

Le moteur accompagne la déclaration d’une structure finale d’options. Il retient la dernière paire répétée, résout les préfixes non ambigus, rejette les noms inconnus et applique les contrats aux valeurs finales. Les options sans défaut restent absentes lorsqu’elles sont omises. Les noms d’options et les valeurs littérales sont reconnus sans exécuter de code pendant la déclaration.

La validation de propriété et celle des arguments partagent le même contrôle d’appartenance. Les vecteurs de nombres réels et les listes homogènes de textes littéraux sont pris en charge sur ce chemin. La limite est de 1 024 membres. Un appel autonome à mustBeMember, les énumérations personnalisées, les validateurs utilisateur, plusieurs groupes d’options et l’association avec des entrées répétées ou des positionnels facultatifs ne sont pas couverts par ce lot.

Le moteur conserve les tests du [projet de classes](../examples/project067/main067.m), notamment le partage des références, la restauration après redémarrage du worker et le retour arrière après exception. Le contrat de sérialisation n’a pas changé. Ces contrôles ne prouvent pas la prise en charge générale de classdef.

[Tests Rust](../core/tests/options068.rs) · [Contrôles de type, dimensions et valeurs](../test/parity/options068.py) · [Référence MathWorks des options nommées](https://www.mathworks.com/help/matlab/matlab_prog/validate-name-value-arguments.html) · [mustBeMember](https://www.mathworks.com/help/matlab/ref/mustbemember.html)
