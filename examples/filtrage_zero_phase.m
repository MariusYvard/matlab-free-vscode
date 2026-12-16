% Filtrage aller-retour sur un signal enregistré
t=(0:255)/256;
x=sin(2*pi*4*t)+0.4*sin(2*pi*50*t);
b=fir1(24,0.15);
y=filtfilt(b,1,x);
subplot(2,1,1)
plot(t,x)
title('Signal brut')
subplot(2,1,2)
plot(t,y)
title('Signal filtré')
