sensor = Limits066();
alias = sensor;
alias.Gain = 10;
sensor.Offset = -1.5;
sensor.Samples = [-2 0 2];
alias.Phase = [0 90 180 270];
alias.Ratio = [0.25 0.75];
assert(sensor.Gain == 10);
assert(alias.Offset == -1.5);
