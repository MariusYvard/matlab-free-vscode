function [energy, spectrum] = bandPower(signal)
    spectrum = fft(signal);
    energy = sum(abs(spectrum).^2) / numel(signal);
end
