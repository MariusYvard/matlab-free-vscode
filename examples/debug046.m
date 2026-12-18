%% Damped signal
frequency = 3;
t = 0:0.01:2;
signal = exp(-t).*cos(2*pi*frequency*t);
peak = max(signal);
samples = numel(signal);
disp(samples)
plot(t,signal)
