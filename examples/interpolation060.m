% Resample two irregular series on a shared grid. Compare smoothness,
% shape preservation and the treatment of out-of-range queries.
x = [-2 -0.25 1 1.2 3 7];
y = [2 -1 -1 4 0 1];
w = [-1 3 0 0 1 -3];
q = -3:0.125:8;
channels = [y(:) w(:)];
pchip060 = interp1(x,channels,q,'pchip');
spline060 = interp1(x,channels,q,'spline','extrap');
makima060 = interp1(x,channels,q,'makima');
complex060 = interp1(x,y+1i*w,q,'pchip');
backward060 = interp1(fliplr(x),fliplr(y),q,'spline',-42);
linear060 = interp1(x,y,q,'linear','extrap');
nearest060 = interp1(x,y,q,'nearest',-1);
previous060 = interp1(x,y,q,'previous',-1);
next060 = interp1(x,y,q,'next',-1);
implicit060 = interp1(y,[1.5 2.5 3.5 4.5 5.5]);
column060 = interp1(y,[1.5;2.5;3.5;4.5;5.5],'pchip');
matrix060 = interp1(x,y,[-3 -0.5 0;1.1 2 8],'spline');
quadratic060 = interp1([0 2 5],[1 7 31],q,'spline');
