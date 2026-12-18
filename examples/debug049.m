base = 10;
for k = 1:3
    [total, gap] = pair049(base, k);
    disp(total)
    disp(gap)
end

function [s, d] = pair049(x, y)
    s = x + y;
    d = x - y;
end
