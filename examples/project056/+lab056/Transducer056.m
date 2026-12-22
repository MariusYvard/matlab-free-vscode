classdef Transducer056
    methods
        function y = convert(obj, samples, gain)
            % Scale the measured samples.
            y = samples .* gain;
        end
    end
    methods (Static)
        function gain = coefficient()
            gain = 7;
        end
    end
    methods (Access = protected)
        function y = correction(obj)
            y = 0;
        end
    end
end
