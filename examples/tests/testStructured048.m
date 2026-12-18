function tests = testStructured048
tests = functiontests(localfunctions);
end

function testCalibration(testCase)
samples = [1 2 3 4];
signal = 2*samples + 1;
verifyEqual(testCase,signal,[3 5 7 9]);
verifyEqual(testCase,sum(signal),24);
end

function testTolerance(testCase)
testCase.verifyEqual(0.1+0.2,0.3,'AbsTol',1e-12);
end

function signalTest(testCase)
verifyTrue(testCase,mean([3 5 7 9])==6);
testCase.verifyFalse(2 > 3);
end
