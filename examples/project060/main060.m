% Follow the constructor, inherited getter and two external methods with F12.
import lab060.*
gauge = Gauge060(6);
sample = gauge.Reading;
scaled = gauge.scale(7);
shifted = Gauge060.zeroShift(sample,1);
assert(sample == 6 && scaled == 42 && shifted == 5)
