% Independent calibration and sampling controls, checked by a local function.
x069 = 1:64;
a069 = calibrate069(x069);
b069 = calibrate069(x069,Gain=-3,Stride=2);
c069 = calibrate069(x069,'Offset',1,'Stride',4,'Gain',2);

function y = calibrate069(x,cal,sampling)
arguments
    x (1,:) double {mustBeFinite}
    cal.Gain (1,1) double {mustBeFinite} = 1
    cal.Offset (1,1) double = 0
    sampling.Stride (1,1) double {mustBeInteger,checkStride069} = 1
end
s = sampling.Stride;
y = x(1:s:end) * cal.Gain + cal.Offset;
end

function checkStride069(v)
if v < 1 || v > 16
    error('Stride out of range')
end
end
