function output = scale(obj,factor)
% Multiply the current reading by the calibration factor.
output = obj.Reading * factor;
end
