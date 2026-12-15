t = 0:4095;
x = cos(0.01*t) + 0.2*sin(0.1*t);
moyenne = movmean(x,16);
energie = movsum(x.^2,[31 0]);
variation = diff(moyenne,2,2);
[y,etat] = filter([0.1 0.2 0.1],[1 -0.5 0.25],x);
plot(t,y)
