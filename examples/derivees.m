% Un mobile suit la loi de position x(t) = t^3 - 2 t^2 + t.
% Comparer la vitesse estimée sur la grille et la dérivée exacte.
t = 0:0.1:2;
position = [1 -2 1 0];
vitesse = polyder(position);
distanceAlgebrique = polyint(vitesse, 0);
x = polyval(position, t);
estimation = gradient(x, 0.1);
exacte = polyval(vitesse, t);
disp(vitesse)
disp(polyval(distanceAlgebrique, 2))
plot(t, estimation - exacte)
title('Écart entre vitesse estimée et vitesse analytique')
xlabel('Temps (s)')
ylabel('Écart (m/s)')
