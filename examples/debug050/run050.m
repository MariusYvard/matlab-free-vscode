% Debug in VS Code. Log on line 4, stop on line 5.
A = [1 2; 3 4];
for k = 1:4
    score = scale050.apply(A,k);
    result = offset050(score);
    disp(result)
end
