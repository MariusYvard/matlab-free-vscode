% Analyse d'un filtre à 1 kHz
b = [0.2];
a = [1 -0.8];
[H,f] = freqz(b,a,256,1000);
[h,t] = impz(b,a,40,1000);
gain = mag2db(abs(H));
niveau = median(gain);
dispersion = var(gain);
subplot(2,1,1);
plot(f,gain);
title('Gain en dB');
xlabel('Fréquence en Hz');
subplot(2,1,2);
stem(t,h);
title('Réponse impulsionnelle');
xlabel('Temps en secondes');
