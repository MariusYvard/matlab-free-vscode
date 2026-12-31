classdef Recorder072 < handle
    properties (SetAccess = protected)
        Total = 0
        Count = 0
    end
    methods
        function y = record(obj,x)
            obj.Total = obj.Total + x;
            obj.Count = obj.Count + 1;
            y = obj.Total;
        end
    end
end
