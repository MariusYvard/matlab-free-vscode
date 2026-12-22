function multirate057
% Independent MATLAB reference. Solve all five algebraic equations together.
% The extension instead eliminates the controller output and solves for y.
g = ss([.45 .1;-.05 .3],eye(2),[1 0;0 1;1 -1],[.2 0;0 .1;.1 -.2],.03);
h = ss(.125*eye(2),[.2 0 .2;0 .25 -.125],[0 .5;.25 0],[.5 0 .25;.1 .25 .1],.04);
k = (0:240)';
r = [sin(.03*k),cos(.05*k)];
[Y057,T057,X057,V057] = response(g,h,r,1,2,-1);
[P057,Q057,S057,W057] = response(g,h,r,2,1,1);
RLC057 = circuit();
save('multirate057.mat','Y057','T057','X057','V057','P057','Q057','S057','W057','RLC057','-v7');
end

function [Y,T,X,V] = response(g,h,r,pg,ph,polarity)
[Ag,Bg,Cg,Dg] = ssdata(g);
[Ah,Bh,Ch,Dh] = ssdata(h);
nt = size(r,1);
T = (0:nt-1)'*.01;
Y = zeros(nt,3);
V = zeros(nt,2);
X = zeros(nt,4);
x = [1;-2];
z = [.5;-.25];
y = zeros(3,1);
v = zeros(2,1);
for j = 1:nt
    samplePlant = mod(j-1,3) == pg;
    sampleReturn = mod(j-1,4) == ph;
    X(j,:) = [x;z]';
    M = eye(5);
    rhs = [y;v];
    if samplePlant
        M(1:3,4:5) = -polarity*Dg;
        rhs(1:3) = Cg*x + Dg*r(j,:)';
    end
    if sampleReturn
        M(4:5,1:3) = -Dh;
        rhs(4:5) = Ch*z;
    end
    pair = M\rhs;
    y = pair(1:3);
    v = pair(4:5);
    Y(j,:) = y';
    V(j,:) = v';
    if samplePlant
        x = Ag*x + Bg*(r(j,:)' + polarity*v);
    end
    if sampleReturn
        z = Ah*z + Bh*y;
    end
end
end

function data = circuit()
% Same implicit Euler step as the default viewer, but in charge/current
% coordinates instead of a nodal network. Preserve the off-grid supply edge.
t = (0:200)'*.01;
grid = sort([t; .035]);
x = zeros(2,1);
data = zeros(numel(grid),8);
A = [0 1;-2 -2];
dissipation = 0;
work = 0;
for j = 2:numel(grid)
    dt = grid(j)-grid(j-1);
    supply = 4*(grid(j-1) >= .035);
    prev = x(2);
    x = (eye(2)-dt*A)\(x+dt*[0;supply]);
    q = x(1);
    i = x(2);
    dissipation = dissipation + dt*(prev^2+i^2);
    work = work + .5*dt*supply*(prev+i);
    residual = q^2+.5*i^2+dissipation-work;
    data(j,:) = [grid(j) 2*q i q^2 .5*i^2 dissipation work residual];
end
data = data(grid~=.035,:);
end
