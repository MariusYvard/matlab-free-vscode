% Use F12 or hover on Gain and Unit. The properties are not function calls.
probe = Probe058();
value = probe.Gain * 6;
unit = Probe058.Unit;
assert(value == 42)
assert(strcmp(unit,'V'))
