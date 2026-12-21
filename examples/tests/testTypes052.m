classdef testTypes052 < matlab.unittest.TestCase
    properties (TestParameter)
        gain = {2,4};
        offset = {-1,1};
    end
    methods (Test)
        function calibration(tc,gain,offset)
            raw = [1 2 3];
            calibrated = gain * raw + offset;
            tc.verifyEqual((calibrated-offset)/gain,raw,'RelTol',1e-12);
            tc.assertEqual(calibrated(3),3*gain+offset);
        end
        function sensorDrift(tc)
            tc.verifyEqual([0.0001 100.05],[0 100],'AbsTol',0.001,'RelTol',0.001);
        end
    end
end
