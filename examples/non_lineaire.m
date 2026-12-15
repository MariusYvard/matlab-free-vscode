% Deux équations, deux inconnues. La solution proche du départ est [2;1].
[x,residu,etat,info]=fsolve(@(u) [u(1)^2+u(2)-5;u(1)+u(2)^2-3],[1;1]);
disp(x)
disp(residu)
disp(etat)
disp(info.funcCount)
[b,a]=butter(3,[0.2 0.6],'bandpass');
[c,d]=butter(3,[0.2 0.6],'stop');
impulsion=[1 zeros(1,63)];
subplot(2,1,1)
plot(filter(b,a,impulsion))
title('Passe-bande')
subplot(2,1,2)
plot(filter(c,d,impulsion))
title('Coupe-bande')
