classdef Sensor054
    methods
        function obj = Sensor054()
            % Create a sensor.
        end
        function y = read(obj)
            y = 6;
        end
    end
    methods (Static)
        function y = gain(x)
            % Apply the calibration factor.
            y = 7*x;
        end
    end
    methods (Static, Access = private)
        function y = hidden(x)
            y = x;
        end
    end
end
