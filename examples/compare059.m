%% Oscillations amorties
t = linspace(0,4,401);
x = exp(-0.65*t).*sin(6*t);
v = exp(-0.65*t).*(6*cos(6*t)-0.65*sin(6*t));
subplot(2,1,1)
plot(t,x)
title('Déplacement')
xlabel('Temps (s)')
ylabel('Position (m)')
subplot(2,1,2)
plot(t,v)
title('Vitesse')
xlabel('Temps (s)')
ylabel('Vitesse (m/s)')
