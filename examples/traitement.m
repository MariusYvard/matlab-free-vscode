% Lissage par convolution et énergie cumulée
t = 0:0.01:2;
x = sin(2*pi*3*t) + 0.3*cos(2*pi*35*t);
h = hann(11)';
h = h/sum(h);
y = conv(x,h,'same');
energie = cumtrapz(t,y.^2);
niveau = rms(y);
reperes = interp1(t,y,[0.125 0.375 0.625]);
subplot(3,1,1);
plot(t,x);
title('Signal brut');
subplot(3,1,2);
plot(t,y);
title('Signal filtré');
subplot(3,1,3);
plot(t,energie);
title('Énergie cumulée');
