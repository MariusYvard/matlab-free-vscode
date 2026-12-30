% Sweep two acquisition weights and two calibration modes on a shared probe.
sensor = Probe067();
alias = sensor;
series = zeros(256,8);
for k = 1:256
    sample = (k-128)/16;
    gain = 1+k/100;
    alias.Gain = gain;
    basic = readout067(sample);
    adjusted = readout067(sample,gain);
    manual = readout067(sample,gain,-0.125);
    observed = sensor.record(sample);
    scaled = alias.record(sample,2);
    [routed,residual] = route067(sample,mod(k,5));
    series(k,:) = [double(basic) double(adjusted) double(manual) observed scaled routed residual sensor.Total];
end
assert(isa(sensor.Gain,'single'));
assert(isa(adjusted,'single'));
assert(isa(observed,'double'));
assert(isa(series,'double'));
assert(alias.Total==sensor.Total);
disp(series(256,:));
