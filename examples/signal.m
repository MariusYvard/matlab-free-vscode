%% Signal et énergie
t = linspace(0, 2*pi, 201);
y = sin(t) + 0.25*cos(3*t);
energie = mean(y.^2)
plot(t, y)

%% Résolution et résidu
A = [3 1; 1 2];
b = [9; 8];
x = A\b
residu = norm(A*x - b)
