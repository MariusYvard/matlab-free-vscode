classdef Capteur
    properties
        Gain = 1
        Offset = 0
    end
    methods
        function obj = Capteur(gain,offset)
            obj.Gain = gain;
            obj.Offset = offset;
        end
        function y = mesurer(obj,x)
            y = obj.Gain .* x + obj.Offset;
        end
        function obj = regler(obj,gain)
            obj.Gain = gain;
        end
    end
end
