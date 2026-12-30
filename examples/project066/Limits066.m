classdef Limits066 < handle
    properties
        Gain (1,1) double {mustBeGreaterThan(Gain,0),mustBeLessThanOrEqual(Gain,10)} = 1
        Offset (1,1) double {mustBeGreaterThanOrEqual(Offset,-1.5),mustBeLessThan(Offset,2)} = 0
        Samples {mustBeInRange(Samples,-2,2)} = 0
        Phase {mustBeInRange(Phase,0,360,'exclude-upper')} = 0
        Ratio {mustBeInRange(Ratio,0,1,'exclude-lower','exclude-upper')} = 0.5
    end
end
