classdef Scaled070 < Meter070
    properties (Access = private)
        Factor = 3
    end
    methods
        function y = read(obj)
            y = read@Meter070(obj) * obj.Factor;
        end
    end
    methods (Hidden)
        function y = calibration(obj)
            y = obj.Factor;
        end
    end
    methods (Access = private)
        function y = raw(obj)
            y = obj.Sample;
        end
    end
end
