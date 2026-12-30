function value = readout067(sample,gain,bias)
% Apply a calibration and return a finite, single-precision reading.
arguments
    sample (1,1) double {mustBeFinite,mustBeReal}
    gain (1,1) single {mustBeFinite,mustBePositive} = 1.25
    bias (1,1) double {mustBeFinite,mustBeReal} = double(gain)/8
end
arguments (Output)
    value (1,1) single {mustBeFinite,mustBeReal}
end
value = sample*double(gain)+bias;
end
