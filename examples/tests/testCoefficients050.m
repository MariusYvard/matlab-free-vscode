classdef testCoefficients050 < matlab.unittest.TestCase
    properties
        Samples
    end
    properties (TestParameter)
        gain = {2, 4};
    end
    methods (TestClassSetup)
        function prepareClass(tc)
            tc.Samples = [1 2 3];
        end
    end
    methods (TestMethodSetup)
        function center(tc)
            tc.Samples = tc.Samples - mean(tc.Samples);
        end
    end
    methods (Test)
        function scale(tc, gain)
            tc.verifyNumElements(tc.Samples, 3);
            tc.verifyEqual(tc.Samples * gain, [-1 0 1] * gain);
            tc.Samples = [];
            tc.assertEmpty(tc.Samples);
        end
        function hasSignal(tc)
            tc.verifyNotEmpty(tc.Samples);
            tc.assertEqual(tc.Samples, [-1 0 1]);
        end
    end
    methods (TestClassTeardown)
        function release(tc)
            tc.verifyEqual(tc.Samples, [1 2 3]);
            tc.Samples = [];
        end
    end
end
