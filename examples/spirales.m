% Comparer deux trajectoires et inspecter les échantillons.
t=(0:8191)/8192;
a=2*pi*130*t;
subplot(1,2,1)
plot3(cos(a),sin(a),t)
title('Hélice à 130 tours')
subplot(1,2,2)
r=1-0.8*t;
plot3(r.*cos(a),r.*sin(a),t)
title('Spirale conique')
zlabel('Temps (s)')
