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
schedule = [5 1 0;7 0 1;10 -1 0;35 1 1;60 0 -1;100 1 1;190 -1 1;615 0 1;2400 1 1];
[Y058,T058,X058,V058] = response(g,h,r,1,2,-1,schedule);
RC058 = switched(true);
RL058 = switched(false);
save('multirate057.mat','Y057','T057','X057','V057','P057','Q057','S057','W057','RLC057','Y058','T058','X058','V058','RC058','RL058','-v7');
end

function [Y,T,X,V] = response(g,h,r,pg,ph,polarity,schedule)
if nargin < 7
    schedule = zeros(0,3);
end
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
for ms = reshape(union((0:nt-1)*10,schedule(:,1)'),1,[])
    j = floor(ms/10)+1;
    output = mod(ms,10)==0;
    samplePlant = output && mod(j-1,3) == pg;
    sampleReturn = output && mod(j-1,4) == ph;
    event = schedule(schedule(:,1)==ms,:);
    if ~isempty(event)
        if event(2) ~= 0
            samplePlant = event(2)>0;
        end
        if event(3) ~= 0
            sampleReturn = event(3)>0;
        end
    end
    if output
        X(j,:) = [x;z]';
    end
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
    if output
        Y(j,:) = y';
        V(j,:) = v';
    end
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

function data = switched(rc)
% One-state circuit: both use x' = U - 2*x. x is internal voltage
% in the lossy capacitor, or branch current in the inductor.
t = (0:200)'*.01;
grid = sort([t; .035]);
data = zeros(numel(grid),8);
x = 2*double(rc)-1;
loss = 0;
work = 0;
for j = 1:numel(grid)
    if j == 1
        dt = 0;
    else
        dt = grid(j)-grid(j-1);
    end
    u = 4-6*(grid(j)>.035);
    prev = x;
    x = (x+dt*u)/(1+2*dt);
    if rc
        currents = (u-[prev x])/2;
        losses = 2*currents.^2+.5*[prev x].^2;
        energy = [.25*x^2 0];
        initial = .25;
    else
        currents = [prev x];
        losses = 2*currents.^2;
        energy = [0 .5*x^2];
        initial = .5;
    end
    loss = loss + dt*mean(losses);
    work = work + dt*u*mean(currents);
    data(j,:) = [grid(j) u-1.5*currents(2) currents(2) energy loss work sum(energy)-initial+loss-work];
end
data = data(grid~=.035,:);
end
