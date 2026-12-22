classdef Sensor060
    properties (Access = protected)
        Raw = 0
    end
    properties (Dependent, SetAccess = private)
        Reading
    end
    methods
        function value = get.Reading(obj)
            value = obj.Raw;
        end
        output = scale(obj,factor)
    end
    methods (Static)
        output = zeroShift(value,offset)
    end
end
