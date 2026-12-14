%% Deux actionneurs, deux capteurs couplés
A = [-1 0.6; -0.5 -1.5];
B = [1 0.2; 0.3 1];
C = [1 0; 0 1];
D = zeros(2,2);
G = ss(A,B,C,D);
Ts = 0.02;
Gd = c2d(G,Ts,'zoh');
t = 0:Ts:6;
[Y,tout,X] = step(Gd,t);
H = freqresp(G,logspace(-2,2,81));
step(Gd,t)
