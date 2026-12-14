% La couche rapide s'efface devant la réponse lente.
t = linspace(0,1,101);
[T,Y] = ode23tb(@(t,y) -1000*(y-cos(t))-sin(t),t,0);
reference = cos(T)-exp(-1000*T);
subplot(2,1,1);
plot(T,Y);
title('Réponse du système raide');
subplot(2,1,2);
plot(T,abs(Y-reference));
title('Écart absolu à la solution analytique');
