% Follow a value through two packages, two class folders and a copy.
import lab061.devices.Sensor061
first = Sensor061.create(12);
second = first;
second.Value = 20;
[scaled,raw] = second.measure(3);
shifted = first.offset(-2);
combined = first + second;
negative = -shifted;
left = 3 * first;
right = second * 4;
values061 = [first.Value second.Value scaled raw shifted.Value combined.Value];
operators061 = [double(negative) left.Value right.Value first.Serial Sensor061.Factor];
flags061 = [isobject(first) isa(first,'lab061.shared.Reading061') first==second first==first];
disp(values061)
disp(operators061)
clear first second shifted combined negative left right
