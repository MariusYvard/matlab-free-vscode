classdef Probe058
    properties (SetAccess = private)
        Gain (1,1) double = 7
    end
    properties (Constant)
        Unit = 'V'
    end
    properties (GetAccess = protected)
        Calibration = 0
    end
    properties (Hidden)
        DebugState = 0
    end
end
