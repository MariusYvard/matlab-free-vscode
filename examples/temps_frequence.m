% Balayage de 16 à 112 Hz en une seconde, échantillonné à 512 Hz.
fs=512;
t=(0:511)/fs;
x=cos(2*pi*(16*t+48*t.^2));
[S,f,temps,P]=spectrogram(x,tukeywin(64,0.5),48,128,fs);
subplot(2,1,1)
plot(t,x)
title('Signal à fréquence croissante')
subplot(2,1,2)
imagesc(10*log10(P+1e-12))
title('Densité spectrale en dB par Hz')
