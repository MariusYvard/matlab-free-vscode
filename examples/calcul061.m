% Comparer deux blocs voisins sans changer la source.
source = reshape(sin((1:768)/13),16,16,3);
work = source;
work(:,:,2:3) = work(:,:,1:2);
work(5:12,5:12,2) = 0;
coeff = dct2(work(:,:,2));
low = zeros(16,16);
low(1:5,1:5) = coeff(1:5,1:5);
detail = idct2(low);
disp(norm(detail-work(:,:,2),'fro'));

% Suréchantillonner une période puis examiner son spectre centré.
t = 0:63;
x = cos(2*pi*5*t/64) + 0.25*sin(2*pi*11*t/64);
y = interpft(x,256);
w = kaiser(256,7.5);
centered = fftshift(fft(y.*w'));
level = mag2db(abs(centered)+1e-12);
plot(-128:127,level);
