classdef Reading061
    properties (Access = protected)
        Raw = 0
    end
    properties (Dependent)
        Value
    end
    properties (Constant)
        Factor = 2
    end
    methods
        function value = get.Value(obj)
            value = obj.Raw * obj.Factor;
        end
        function obj = set.Value(obj,value)
            obj.Raw = value / obj.Factor;
        end
        [scaled,raw] = measure(obj,gain)
    end
end
