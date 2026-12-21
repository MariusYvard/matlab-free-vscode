classdef testTypes051 < matlab.unittest.TestCase
    methods (Test)
        function types(tc)
            tc.verifyClass({'in','out'},'cell');
            tc.assertClass(eye(2),'double');
        end
        function calibration(tc)
            tc.verifyNotEqual([1 2 3],[1 3 3]);
        end
    end
end
