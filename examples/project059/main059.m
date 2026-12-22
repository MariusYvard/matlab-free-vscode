% Follow scale, the getter and the setter using F12 on each member.
meter = lab059.Meter059(6);
scaled = meter.scale(7);
sample = meter.Reading;
meter.Reading = 8;
assert(scaled == 42 && sample == 6 && meter.Reading == 8)
