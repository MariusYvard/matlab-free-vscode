classdef Meter070
    properties (Access = protected)
        Sample = 5
    end
    methods
        function y = read(obj)
            y = obj.Sample;
        end
    end
end
