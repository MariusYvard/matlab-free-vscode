% Angles in degrees, including cardinal angles and negative turns.
angles = [-720 -270 -180 -45 0 30 90 180 360];
sinDegrees = sind(angles);
cosDegrees = cosd(angles);
radians = deg2rad(angles);
backDegrees = rad2deg(radians);
tanDegrees = tand([-135 -45 -30 0 30 45 135]);
inverseTan = atan(tanDegrees);
inverseTanDegrees = atand(tanDegrees);
ratios = [-1 -0.5 0 0.5 1];
inverseSin = asin(ratios);
inverseCos = acos(ratios);
inverseSinDegrees = asind(ratios);
inverseCosDegrees = acosd(ratios);

% Row and column inputs exercise implicit expansion and the origin.
across = [-3 -2 0 1];
up = [-3; 0; 2];
quadrants = atan2(up, across);
directions = atan2d(up, across);
radii = hypot(across, up);

% Cylindrical coordinates (height carried through) and a 3-D grid.
x = [3 0 -4; 4 -3 0];
y = [4 0 -3; 0 4 2];
z = [1 2 3; -2 0 4];
[polarAngles, polarRadii, polarHeights] = cart2pol(x, y, z);
[planeX, planeY, planeZ] = pol2cart(polarAngles, polarRadii, polarHeights);
vx = reshape([-1 2 0 1 -2 3 0 0], 2, 2, 2);
vy = reshape([4 0 0 2 -1 -5 0 0], 2, 2, 2);
vz = reshape([0 3 2 -1 1 4 0 -3], 2, 2, 2);
[azimuths, elevations, distances] = cart2sph(vx, vy, vz);
[volumeX, volumeY, volumeZ] = sph2cart(azimuths, elevations, distances);
