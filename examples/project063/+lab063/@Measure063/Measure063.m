classdef Measure063 < handle
    properties (Access=private)
        Raw = 0
    end
    properties (Dependent)
        Value
    end
    properties (SetAccess=protected)
        Gain = 1
    end
    methods
        function obj = Measure063(initial)
            if nargin > 0
                obj.Value = initial;
            end
        end
        function n = get.Value(obj)
            n = obj.Raw;
        end
        function set.Value(obj,n)
            assert(n >= 0)
            obj.Raw = n;
        end
        function n = reading(obj)
            n = obj.Value * obj.Gain;
        end
    end
    methods (Sealed)
        function shift(obj,delta)
            obj.Value = obj.Value + delta;
        end
    end
end
