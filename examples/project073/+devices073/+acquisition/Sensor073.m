classdef Sensor073 < logging073.Recorder073
    properties (Access = private)
        Calibration
    end
    methods
        function obj = Sensor073(calibration)
            obj.Calibration = calibration;
        end
        function y = record(obj,x)
            scale = obj.Calibration;
            y = record@logging073.Recorder073(obj,scale.apply(x));
        end
    end
end
