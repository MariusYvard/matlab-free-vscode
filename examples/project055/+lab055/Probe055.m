classdef Probe055
    properties
        Gain
    end
    methods
        function obj = Probe055(gain)
            obj.Gain = gain;
        end
        function y = measure(obj, input, bias)
            % Apply the gain and subtract the measurement bias.
            y = obj.Gain * input - bias;
        end
    end
    methods (Access = private)
        function g = calibration(obj)
            g = obj.Gain;
        end
    end
end
