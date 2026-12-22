classdef testLength056 < matlab.unittest.TestCase
    methods (Test)
        function sampleWindow(tc)
            samples = [1 2 3; 4 5 6];
            tc.verifyLength(samples,3);
            tc.verifyNumElements(samples,6);
        end
        function noSamples(tc)
            tc.assertLength([],0);
        end
    end
end
