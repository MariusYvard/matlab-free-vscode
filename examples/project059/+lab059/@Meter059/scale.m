function output = scale(obj,factor)
% Apply a calibration factor to the measured sample.
output = obj.rawSample() * factor;
end
