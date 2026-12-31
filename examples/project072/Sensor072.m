classdef Sensor072 < Recorder072
    properties (Access = private)
        Calibration
    end
    methods
        function obj = Sensor072(calibration)
            obj.Calibration = calibration;
        end
        function y = record(obj,x)
            scale = obj.Calibration;
            y = record@Recorder072(obj,scale.apply(x));
        end
    end
end
