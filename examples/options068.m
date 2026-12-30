% Optional calibration and decimation with explicit validation
x068 = 1:64;
a068 = adjust068(x068);
b068 = adjust068(x068,Gain=3,Mode='reverse',Stride=2);
c068 = adjust068(x068,'Stride',4,'Gain',-1,'Gain',2,'Offset',1);

function y = adjust068(x,opts)
arguments
    x (1,:) double {mustBeFinite}
    opts.Gain (1,1) double {mustBeFinite} = 1
    opts.Mode {mustBeMember(opts.Mode,{'direct','reverse'})} = 'direct'
    opts.Stride (1,1) double {mustBeMember(opts.Stride,[1 2 4 8])} = 1
    opts.Offset (1,1) double = 0
end
s = opts.Stride;
y = x(1:s:end) * opts.Gain + opts.Offset;
if strcmp(opts.Mode,'reverse')
    y = -y;
end
end
