classdef Sensor066 < handle
    properties
        Count (1,1) double {mustBePositive,mustBeInteger} = 1
        Values (1,:) double {mustBeFinite,mustBeReal} = 0
    end
end
