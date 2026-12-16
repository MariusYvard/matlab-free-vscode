% Compare the waveform and the trajectory in one reusable figure panel.
t = (0:8191)/8192;
x = cos(2*pi*7*t);
y = sin(2*pi*7*t);
subplot(1,2,1);
plot(t,x);
title('Oscillation');
xlabel('Temps (s)');
ylabel('Amplitude');
subplot(1,2,2);
plot3(x,y,t);
title('Trajectoire 3D');
xlabel('X');
ylabel('Y');
zlabel('Temps (s)');
