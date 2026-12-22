classdef Probe056 < lab056.Transducer056
    methods
        function value = zero(obj)
            value = obj.correction();
        end
    end
end
