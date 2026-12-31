% Inspect four sensor frames. Bits 1-3 encode the channel, bit 8 an alarm.
frames = uint8([1 130 7 255]);
channels = bitand(frames, uint8(7));
alarms = bitget(frames, 8);
ack = bitset(frames, 8, 0);
assert(isequal(double(channels), [1 2 7 7]));
assert(isequal(double(alarms), [0 1 0 1]));
assert(isequal(double(ack), [1 2 7 127]));
assert(isequal(double(bitor(ack, bitshift(alarms, 7))), double(frames)));
