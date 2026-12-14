%% Figures interactives
t = linspace(0,6*pi,300);
subplot(2,2,1)
plot3(cos(t),sin(t),t)
title('Hélice')
subplot(2,2,2)
scatter3(t,cos(t),sin(t))
title('Nuage de points')
[x,y] = meshgrid(linspace(-3,3,41));
z = cos(x).*sin(y);
subplot(2,2,3)
surf(x,y,z)
title('Surface')
subplot(2,2,4)
mesh(x,y,z)
title('Maillage')
