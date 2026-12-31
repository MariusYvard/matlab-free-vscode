classdef Calibration073
    properties
        Gain (1,1) double {mustBeFinite,mustBePositive} = 1
        Offset (1,1) double {mustBeFinite} = 0
    end
    methods
        function obj = Calibration073(gain,offset)
            obj.Gain = gain;
            obj.Offset = offset;
        end
        function y = apply(obj,x)
            y = obj.Gain*x + obj.Offset;
        end
    end
end
