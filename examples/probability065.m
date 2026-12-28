%% Probabilités de dépassement et seuils à deux côtés
alpha = [0.05 0.01 0.001];
threshold = tinv(1-alpha./2,12);
residual = 2*tcdf(threshold,12,'upper')-alpha;
disp([threshold;residual])

%% Queue gaussienne et saturation de la soustraction
z = [3 6 9];
disp([1-normcdf(z);normcdf(z,0,1,'upper')])

%% Conserver les faibles amplitudes dans le domaine mis à l'échelle
x = [1 10 100 1000];
disp([besselk(1,x);besselk(1,x,1)])

%% Matrice de Pascal de période trois
A = pascal(6,2,'single');
disp(class(A))
disp(A*A*A)
