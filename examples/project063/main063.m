% Explicit parent constructor, protected and class-restricted writes.
import lab063.Channel063
a = Channel063(3,2);
b = Channel063(5,3);
c = Channel063(7,4);
d = Channel063(11,5);
channels = [a b; c d];
alias = channels;
first = lab063.Calibration063.adjust(a,10);
second = lab063.Calibration063.adjust(c,1);
initial063 = [first second b.reading() d.reading()];
% A property list becomes four separate function inputs in column order.
args063 = pack063(99,channels.Value,88);
cells = {channels.Value};
[left,right] = channels(:,2).Value;
[channels(:,1).Value] = deal(right,left);
swapped063 = [alias.Value];
channels.batch(cells{4:-1:1});
changed063 = [alias.Value];
[channels(1,:).Value] = deal(6);
channels(2,2).shift(2);
final063 = [a.reading() c.reading() b.reading() d.reading()];
flags063 = [isa(a,'handle') isa(a,'lab063.Measure063') alias(1)==a a~=b];
% Fill gaps once and give each default element its own handle.
rack(2,3) = Channel063(4,2);
rack(1,1).Value = 8;
rack(2,2).Value = 9;
growth063 = [rack.Value rack(1,1)~=rack(1,2)];
delete(rack);
clear rack
disp(initial063)
disp(args063)
disp(final063)
delete(channels);
clear a b c d channels alias
