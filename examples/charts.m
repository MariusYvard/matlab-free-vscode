%% Graphiques de mesures
x = 0:10;
y = sin(x);
subplot(2,3,1)
bar(x,y)
subplot(2,3,2)
stairs(x,y)
subplot(2,3,3)
stem(x,y)
subplot(2,3,4)
histogram(y,5)
[X,Y] = meshgrid(linspace(-2,2,31));
Z = X.^2 - Y.^2;
subplot(2,3,5)
contour(Z)
subplot(2,3,6)
imagesc(Z)
