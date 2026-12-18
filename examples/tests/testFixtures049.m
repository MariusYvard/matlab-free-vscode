function tests = testFixtures049
tests = functiontests(localfunctions);
end

function setup(testCase)
testCase.TestData.Values = [3 5 7];
end

function testTotal(testCase)
verifyEqual(testCase, sum(testCase.TestData.Values), 15);
end

function testCenter(testCase)
verifyEqual(testCase, mean(testCase.TestData.Values), 5);
end

function teardown(testCase)
verifySize(testCase, testCase.TestData.Values, [1 3]);
testCase.TestData.Values = [];
end
