classdef testCalibration049 < matlab.unittest.TestCase
    properties
        Gain
        Samples
    end

    methods (TestMethodSetup)
        function prepare(tc)
            tc.Gain = 7;
            tc.Samples = [2 4 6];
        end
    end

    methods (Test)
        function scalesSamples(tc)
            signal = tc.Gain * tc.Samples;
            tc.verifyEqual(signal, [14 28 42]);
        end

        function averagesSamples(tc)
            tc.verifyEqual(mean(tc.Samples), 4);
        end
    end

    methods (TestMethodTeardown)
        function finish(tc)
            tc.verifySize(tc.Samples, [1 3]);
            tc.Samples = [];
        end
    end
end
