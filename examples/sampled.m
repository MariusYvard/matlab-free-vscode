%% Maintien d'ordre zéro et trajectoire d'état
Ts = 0.05;
t = 0:Ts:6;
G = ss([0 1; -4 -1],[0; 4],[1 0],0);
Gd = c2d(G,Ts,'zoh');
[Ad,Bd,Cd,Dd] = ssdata(Gd);
[y,tout,x] = step(Gd,t);
K = pid(1.2,0.5,0,0,Ts);
H = feedback(series(K,Gd),1);
subplot(2,1,1)
stairs(t,y)
title('Système échantillonné')
subplot(2,1,2)
stairs(t,step(H,t))
title('Boucle fermée avec PI discret')
