classdef Channel063 < lab063.Measure063
    properties (SetAccess=?lab063.Calibration063)
        Offset = 0
    end
    properties (Hidden)
        Version = 63
    end
    methods
        function obj = Channel063(initial,gain)
            if nargin == 0
                initial = 0;
                gain = 1;
            end
            obj = obj@lab063.Measure063(initial);
            obj.Gain = gain;
        end
        function n = reading(obj)
            n = reading@lab063.Measure063(obj) + obj.Offset;
        end
        batch(obj,varargin)
    end
end
