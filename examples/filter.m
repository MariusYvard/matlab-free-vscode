%% Nettoyer des mesures et calculer leur énergie
samples = [-2 3 NaN 0 4 Inf];
valid = isfinite(samples) & samples > 0;
kept = samples(valid);
positions = find(valid)
gain = 2;
scale = @(x) gain * x;
gain = 10;
scaled = arrayfun(scale, kept);
power = sum(scaled.^2)
lengths = cellfun(@numel, {samples, kept})
clear scale
