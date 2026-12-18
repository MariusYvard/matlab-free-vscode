%% MATLAB Free · Test Explorer
samples = [1 2 3 4];
signal = 2*samples + 1;
assert(sum(signal) == 24, 'Unexpected sum');
assert(mean(signal) == 6, 'Unexpected mean');
disp('Signal OK')
