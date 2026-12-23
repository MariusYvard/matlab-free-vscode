function [scaled,raw] = measure(obj,gain)
scaled = obj.Value * gain;
raw = obj.Raw;
end
