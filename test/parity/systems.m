% Full and triangular solves with multiple right-hand sides.
coeff = [4 2 -1; 3 6 1; -2 1 5];
loads = [6 2; 3 1; -4 5];
directX = linsolve(coeff, loads);
complexX = linsolve([2+1i 3; -1i 4-2i], [1 2i; -3 2]);
lowerA = tril(coeff);
upperA = triu(coeff);
lowerX = linsolve(lowerA, loads, struct('LT', true));
upperX = linsolve(upperA, loads, struct('UT', true));
complexCoeff = coeff + 1i * eye(3);
adjointX = linsolve(complexCoeff, loads, struct('TRANSA', true));
sample = reshape(1:12, 4, 3);
lowOffset = tril(sample, -1);
highOffset = triu(sample, 1);
flags = 1 * [istril(lowerA) istriu(upperA) istriu(lowerA) istril(upperA)];

% Overdetermined, underdetermined, dependent and complex systems.
design = [1 0; 1 1; 1 2; 1 3];
readings = [2 3; 4 2; 7 4; 8 5];
[tallX, tallRank] = linsolve(design, readings);
tallMin = lsqminnorm(design, readings);
wideMin = lsqminnorm([1 0 1; 0 1 1], [1 3; 2 4]);
dependentMin = lsqminnorm([1 0 1; 0 1 1; 1 1 2], [1; 2; 4]);
complexMin = lsqminnorm([1 2i 1; -1i 1 2], [2+1i; -3]);
limitedMin = lsqminnorm([1 0 0; 0 1e-10 0; 0 0 2], [2; 3; 4], 1e-8);
