classdef Counter062 < handle
    properties (Access = private)
        Raw = 0
    end
    properties (Dependent)
        Amount
    end
    properties
        Peer = []
    end
    methods
        function obj = Counter062(amount)
            if nargin > 0
                obj.Amount = amount;
            end
        end
        function amount = get.Amount(obj)
            amount = obj.Raw;
        end
        function set.Amount(obj,amount)
            assert(amount >= 0)
            obj.Raw = amount;
        end
        function add(obj,delta)
            obj.Amount = obj.Amount + delta;
        end
        function amount = increment(obj)
            obj.add(1);
            amount = obj.Amount;
        end
    end
end
