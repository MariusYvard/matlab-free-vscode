classdef Meter059
    properties (Dependent)
        Reading
    end
    properties (Access = private)
        Raw
    end
    methods
        function obj = Meter059(sample)
            obj.Raw = sample;
        end
        function value = get.Reading(obj)
            value = obj.Raw;
        end
        function obj = set.Reading(obj,value)
            obj.Raw = value;
        end
        output = scale(obj,factor)
    end
    methods (Access = private)
        value = rawSample(obj)
    end
end
