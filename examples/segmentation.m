% Chaque colonne de la grille est une colonne de pixels.
[x,y]=meshgrid(-3:0.1:3,-3:0.1:3);
imageBrute=mat2gray(exp(-x.^2-y.^2)+0.09*sin(17*x).*cos(11*y));
imageLisse=imgaussfilt(imageBrute,1.5);
masque=imbinarize(imageLisse);
subplot(2,2,1)
imagesc(imageBrute)
title('Intensité')
subplot(2,2,2)
imagesc(imageLisse)
title('Lissage gaussien')
subplot(2,2,3)
imagesc(masque)
title('Masque automatique')
subplot(2,2,4)
imagesc(imresize(imageLisse,[24 24],'bilinear'))
title('Réduction 24 x 24')
