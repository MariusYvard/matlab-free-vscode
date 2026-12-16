% Étalonner les deux capteurs puis appliquer les mêmes paramètres à un autre lot.
etalon=[1 10;2 20;3 30];
[references,centres,echelles]=normalize(etalon);
mesures=[3 40;4 20;1 10];
scores=normalize(mesures,'center',centres,'scale',echelles);
disp(centres)
disp(echelles)
disp(scores)
plot(1:3,vecnorm(scores,2,2))
title('Norme de l''écart des deux capteurs après étalonnage')
