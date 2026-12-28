%% Comparer deux champs échantillonnés sur la même grille
[X,Y] = meshgrid(-3:0.15:3);
A = sin(X).*cos(Y);
B = A + 0.4*exp(-(X.^2+Y.^2));
subplot(1,2,1)
surf(X,Y,A)
title('Champ de référence')
subplot(1,2,2)
surf(X,Y,B)
title('Perturbation gaussienne')
