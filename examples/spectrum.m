%% Signal complexe à 5 Hz
fs = 64;
t = (0:63)/fs;
x = exp(2i*pi*5*t);
[report, recovered] = analyse(x,fs);
history = {'entrée', x; 'spectre', report};
peak = history{2,2}.frequency
errorNorm = norm(x - recovered)
plot(report.axis, report.magnitude)

function [s, reconstructed] = analyse(x,fs)
    n = numel(x);
    spectrum = fft(x);
    s.axis = (0:n-1)*fs/n;
    s.spectrum = spectrum;
    s.magnitude = abs(spectrum)/n;
    [amplitude, index] = max(s.magnitude);
    s.amplitude = amplitude;
    s.frequency = s.axis(index);
    reconstructed = ifft(spectrum);
end
