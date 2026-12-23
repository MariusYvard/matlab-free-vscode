classdef Sample062
    properties
        Value (1,1) double = 0
    end
    methods
        function obj = Sample062(value)
            if nargin > 0
                obj.Value = value;
            end
        end
        function result = total(obj)
            result = sum([obj.Value]);
        end
    end
end
