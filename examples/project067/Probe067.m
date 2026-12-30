classdef Probe067 < handle
    properties
        Gain (1,1) single {mustBeFinite,mustBePositive} = 1
        Total (1,1) double {mustBeFinite,mustBeReal} = 0
    end
    methods
        function value = record(obj,sample,weight)
            arguments
                obj
                sample (1,1) double {mustBeFinite,mustBeReal}
                weight (1,1) double {mustBeFinite,mustBePositive} = 1
            end
            value = sample*double(obj.Gain)*weight;
            obj.Total = obj.Total+value;
        end
    end
end
