%% Appel de la fonction définie dans bandPower.m
samples = [0 1 0 -1];
[energy, spectrum] = bandPower(samples);
record = struct('name', 'cycle', 'energy', energy);
record.channels = {samples, spectrum};
disp(record.energy)
disp(real(ifft(record.channels{2})))
