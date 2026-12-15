% Filtre passe-bas à 100 Hz pour un signal échantillonné à 1 kHz
fs=1000;
t=(0:499)/fs;
x=sin(2*pi*40*t)+0.4*sin(2*pi*220*t);
[b,a]=butter(4,100/(fs/2),'low');
y=filter(b,a,x);
subplot(2,1,1)
plot(t,x)
title('Signal original')
subplot(2,1,2)
plot(t,y)
title('Signal filtré')
