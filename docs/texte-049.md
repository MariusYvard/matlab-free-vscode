# Concaténer et découper du texte

Le moteur 0.49.0 traite les vecteurs de caractères et certaines cellules de texte. Voir [l’exemple](../examples/texte049.m), les [tests Rust](../core/tests/text049.rs) et les [sorties de comparaison MATLAB](../test/parity/scripts049.m).

- [strcat](https://www.mathworks.com/help/matlab/ref/strcat.html) retire les blancs ASCII de fin des vecteurs de caractères et conserve les espaces dans les cellules. Les tableaux de cellules ont les mêmes dimensions ou contiennent un seul élément à répéter.
- [strsplit](https://www.mathworks.com/help/matlab/ref/strsplit.html) renvoie une ligne de cellules et, sur demande, les séparateurs rencontrés. Sans délimiteur, les espaces sont reconnus via la classification Unicode de Rust. Un texte ou une cellule de délimiteurs littéraux est accepté. Les séparateurs adjacents sont regroupés par défaut. Utiliser `'CollapseDelimiters',false` pour garder les champs vides.

Les guillemets simples sont conseillés. Le moteur ne distingue pas tous les types MATLAB string et char. Les matrices de caractères à plusieurs lignes, les expressions régulières et les échappements spéciaux de délimiteurs ne sont pas interprétés comme sous MATLAB. Le découpage est borné à 64 délimiteurs et 16 384 champs. Une entrée ambiguë ou très coûteuse peut être refusée.
