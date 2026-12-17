% Une sonde décrit quatre tours le long d’une sphère de rayon 5 m.
t = linspace(0, 1, 721);
azimut = deg2rad(1440 * t);
elevation = deg2rad(160 * t - 80);
[x, y, z] = sph2cart(azimut, elevation, 5);
[direction, hauteur, rayon] = cart2sph(x, y, z);
disp(round([min(rayon) max(rayon)]))
disp(round(rad2deg([min(hauteur) max(hauteur)])))
plot3(x, y, z)
title('Trajectoire de la sonde sur une sphère de rayon 5 m')
