% Calibrer un capteur par moindres carrés avec une pente et un décalage.
t = [0; 1; 2; 3];
A = [1 0; 1 1; 1 2; 1 3];
mesures = [2; 4; 7; 8];
[parametres, rang] = linsolve(A, mesures);
disp(rang)
disp(round(10 * parametres))
residus = mesures - A * parametres;
plot(t, residus)
title('Résidus après étalonnage linéaire')

% Répartir deux charges sur trois actionneurs avec un effort minimal.
couplage = [1 0 1; 0 1 1];
efforts = lsqminnorm(couplage, [1; 2]);
disp(abs(round(3 * efforts)))
