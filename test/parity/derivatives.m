% Direction, spacing, complex values and one-sided endpoint differences.
rowSlope = gradient([1 3 2 7]);
colSlope = gradient([0; 1; 16; 36; 100], [0; 1; 4; 6; 10]);
complexSlope = gradient([1+2i 2+3i 4-5i 1-3i 3+7i], 0.25);
fieldData = [2 5 10 17; 3 7 11 19; 5 13 23 37];
[surfaceX, surfaceY] = gradient(fieldData, 2, 0.5);
blocks = reshape(1:24, 2, 3, 4);
[volumeX, volumeY, volumeZ] = gradient(blocks, 2, 0.25, 3);

coeff = [2 -1 4 3];
derivative = polyder(coeff);
primitive = polyint(coeff, -2);
top = [1 -3 2];
bottom = [1 0 1];
productSlope = polyder(top, bottom);
[quotientTop, quotientBottom] = polyder(top, bottom);
flatSlope = polyder(8);
