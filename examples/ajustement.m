% Ajustement exponentiel avec contraintes sur l’amplitude et le taux.
t = (0:0.25:2)';
y = 3*exp(-0.7*t);
[p,cout,residu,etat,info]=lsqnonlin(@(u) u(1)*exp(-u(2)*t)-y,[1;1],[0;0],[5;3]);
disp(p)
disp(cout)
disp(etat)
plot(t,y)
