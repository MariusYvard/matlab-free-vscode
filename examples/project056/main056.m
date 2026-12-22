% MATLAB class navigation example. Open this folder and use F12 on convert.
probe = lab056.Probe056();
gain = lab056.Probe056.coefficient();
answer = probe.convert([2 4 6], gain) + probe.zero();
assert(isequal(answer, [14 28 42]))
