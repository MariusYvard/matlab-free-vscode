%% Closed-loop analysis
plant = tf(1,[1 1]);
closedLoop = feedback(plant,1);
time = 0:0.01:4;
signal = step(closedLoop,time);
plot(time,signal)
%% Windowing
windowed = signal .* hann(numel(signal));
disp(max(windowed))
