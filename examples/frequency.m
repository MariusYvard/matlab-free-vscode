%% Réponse fréquentielle en boucle ouverte
G = ss([0 1; -4 -1],[0; 4],[1 0],0);
K = pid(1.2,0.5,0.08,0.02);
L = series(K,G);
w = logspace(-1,2,401);
[mag,phase,omega] = bode(L,w);
[re,im] = nyquist(L,w);
bode(L,w)
nyquist(L,w)
