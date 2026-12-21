classdef testMissing054 < matlab.unittest.TestCase
    methods (Test)
        function sensorLabels(tc)
            labels = ["rpm",string(missing),""];
            tc.verifyClass(labels,'string');
            tc.verifyEqual(ismissing(labels),[false true false]);
            filled = fillmissing(labels,'constant',"Hz");
            tc.verifyEqual(strlength(filled),[3 2 0]);
            tc.verifyTrue(ismissing(labels(2)));
        end
        function sensorReadings(tc)
            samples = [1 NaN 3];
            tc.verifyTrue(anymissing(samples));
            tc.verifyEqual(fillmissing(samples,'constant',-1),[1 -1 3]);
            tc.verifyTrue(ismissing(samples(2)));
        end
    end
end
