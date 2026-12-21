function tests = testSuite050
    tests = functiontests(localfunctions);
end

function setupOnce(tc)
    tc.TestData.Window = [1 3 5 7];
end

function testMean(tc)
    verifyEqual(tc, mean(tc.TestData.Window), 4);
    verifyError(tc, @() assert(mean(tc.TestData.Window) < 0, 'Window:Sign', 'Positive'), 'Window:Sign');
    tc.TestData.Window = [];
    verifyEmpty(tc, tc.TestData.Window);
end

function testSum(tc)
    assertNumElements(tc, tc.TestData.Window, 4);
    verifyEqual(tc, sum(tc.TestData.Window), 16);
end

function teardownOnce(tc)
    verifyNotEmpty(tc, tc.TestData.Window);
    tc.TestData.Window = [];
end
