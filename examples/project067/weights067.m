% Each column adds one sensor to the baseline-only reading.
groups = zeros(32,4);
for row = 1:32
    base = (row-16)/8;
    factor = 1+row/100;
    groups(row,1) = weighted067(base);
    groups(row,2) = weighted067(base,factor,3);
    groups(row,3) = weighted067(base,factor,3,0.75,-base);
    groups(row,4) = weighted067(base,factor,3,0.75,-base,1.1,row/4);
end
assert(isa(groups,'double'));
disp(groups(32,:));
