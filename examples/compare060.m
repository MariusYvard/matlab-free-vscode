%% Température mesurée et écart d'interpolation
% Compare the same irregular measurements on a common time axis.
t = [0 0.3 1.15 1.22 1.7 2.45 3.6 4];
temp = [22 23 38 38 34 31 27 26];
q = linspace(0,4,801);
shape = interp1(t,temp,q,'pchip');
smoothCurve = interp1(t,temp,q,'spline');
subplot(3,1,1)
plot(q,shape)
title('Température · PCHIP')
xlabel('Temps (s)')
ylabel('°C')
subplot(3,1,2)
plot(q,smoothCurve)
title('Température · spline cubique')
xlabel('Temps (s)')
ylabel('°C')
subplot(3,1,3)
plot(q,smoothCurve-shape)
title('Écart · spline moins PCHIP')
xlabel('Temps (s)')
ylabel('ΔT (°C)')
