% Comparer les modes Canvas et WebGL 2 sur la même grille.
x = linspace(-3, 3, 161);
y = linspace(-3, 3, 129)';
Z = cos(y) * sin(x);
mesh(x, y, Z)
surf(x, y, Z)
