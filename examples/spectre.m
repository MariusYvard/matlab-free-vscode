t = (0:127)/100;
x = cos(2*pi*12.5*t);
[P,f] = pwelch(x,hann(32),16,64,100);
[Q,g] = periodogram(x,[],128,100);
plot(f,P);
xlabel('Hz');
title('Densité spectrale de puissance');
