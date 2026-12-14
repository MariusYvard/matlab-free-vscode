%% Réponse d'un système en boucle fermée
t = 0:0.01:5;
G = tf(2,[1 0]);
H = feedback(G,1);
gain = dcgain(H)
[y,ts] = step(H,t);
err = max(abs(y-(1-exp(-2*ts))))
subplot(2,2,1)
step(H,t)
title('Échelon')
subplot(2,2,2)
impulse(H,t)
title('Impulsion')
subplot(2,2,3)
lsim(H,sin(3*t),t)
title('Entrée sinusoïdale')
subplot(2,2,4)
plot(t,filter([0.25 0.25 0.25 0.25],1,sin(3*t)))
title('Moyenne glissante')
