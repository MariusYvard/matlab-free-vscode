classdef Sensor061 < lab061.shared.Reading061
    properties (SetAccess = private)
        Serial (1,1) double = 0
    end
    methods
        function obj = Sensor061(value,serial)
            obj.Value = value;
            obj.Serial = serial;
        end
        function out = plus(left,right)
            out = left;
            out.Value = left.Value + right.Value;
        end
        function out = mtimes(left,right)
            if isa(left,'lab061.devices.Sensor061')
                out = left;
                out.Value = left.Value * right;
            else
                out = right;
                out.Value = left * right.Value;
            end
        end
        function out = uminus(obj)
            out = obj * -1;
        end
        function out = eq(left,right)
            out = left.Value == right.Value;
        end
        function out = double(obj)
            out = obj.Value;
        end
        out = offset(obj,delta)
    end
    methods (Access = private)
        function value = shifted(obj,delta)
            value = obj.Value + delta;
        end
    end
    methods (Static)
        function obj = create(value)
            obj = lab061.devices.Sensor061(value,42);
        end
    end
end
