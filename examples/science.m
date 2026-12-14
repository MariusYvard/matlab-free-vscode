%% Calcul scientifique et affichage
A = [3 1; 1 3];
[V,D] = eig(A);
[U,S,W] = svd(A);
residual = norm(A - U*S*W','fro')
area = integral(@sin,0,pi)
root = fzero(@(x) x.^2-2,[0 2])
[t,y] = ode45(@(t,y) -y,linspace(0,4,41),1);
series = struct('name',{'time','value'},'data',{t,y});
pages = cat(3,A,pinv(A));
[xg,yg] = meshgrid(linspace(-3,3,31));
z = exp(-(xg.^2+yg.^2)/4).*cos(2*xg);
subplot(2,2,1)
plot(t,y)
subplot(2,2,2)
scatter(series(1).data,series(2).data)
subplot(2,2,3)
surf(xg,yg,z)
subplot(2,2,4)
mesh(xg,yg,z)
