% Link Y for both voltages. The current retains its own scale.
t = 0:0.005:2;
subplot(3,1,1);
plot(t,exp(-t).*sin(2*pi*t));
xlabel('Time (s)');
ylabel('Input (V)');
subplot(3,1,2);
plot(t,1.2*exp(-t).*sin(2*pi*t+0.12));
xlabel('Time (s)');
ylabel('Output (V)');
subplot(3,1,3);
plot(t,0.1*cos(2*pi*t));
xlabel('Time (s)');
ylabel('Current (A)');
