function total = weighted067(offset,gain,reading)
% Add any number of calibrated sensor contributions to the baseline.
arguments
    offset (1,1) double {mustBeFinite,mustBeReal}
end
arguments (Repeating)
    gain (1,1) single {mustBeFinite,mustBePositive}
    reading (1,1) double {mustBeFinite,mustBeReal}
end
total = offset;
for j = 1:numel(gain)
    total = total+double(gain{j})*reading{j};
end
end
