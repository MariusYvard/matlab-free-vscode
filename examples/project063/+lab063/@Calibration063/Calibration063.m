classdef (Sealed) Calibration063
    methods (Static)
        function result = adjust(obj,offset)
            obj.Offset = offset;
            result = obj.reading();
        end
    end
end
