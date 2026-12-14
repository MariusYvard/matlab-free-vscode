F = @(t,y,yp) [yp(1)+y(1); y(2)-y(1)^2];
[t,Y] = ode15i(F,linspace(0,1,11),[1;1],[-1;-2]);
clear F
plot(t,Y(:,2));
title('Contrainte algébrique');
