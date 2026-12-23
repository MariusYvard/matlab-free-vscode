% Analyse d'une rampe de fréquence et de ses canaux filtrés
fs = 256;
t = (0:255)'/fs;
x = chirp(t,8,1,80,'linear');
h = [1 1; 2 0; 1 -1]/4;
canaux = fftfilt(h,x,32);
lent = upfirdn(x,h(:,1),1,2);
% Composantes aux fréquences 8, 24.5, 48 et 80 Hz
frequences = [8 24.5 48 80];
composantes = goertzel(canaux,1+frequences);
% Matrices de Gram des deux canaux par fenêtre de 64 points
fenetres = reshape(canaux,64,4,2);
pages = permute(fenetres,[1 3 2]);
gram = pagemtimes(pages,'ctranspose',pages,'none');
energie = gram(1,1,1);
disp(energie);
plot(t,canaux(:,1));
title('Rampe de fréquence filtrée sur la première voie');
xlabel('Temps (s)');
ylabel('Amplitude');
