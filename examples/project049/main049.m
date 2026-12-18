% The entry script and the package each have their own private/gain049.m.
direct = gain049(6);
[scaled, original] = lab049.signal049.apply049(6);
total = direct + scaled;
assert(original == 6)
assert(total == 42)
disp(total)
