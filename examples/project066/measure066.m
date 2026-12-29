sensor=Sensor066();
sensor.Values=[1 2 3 4];
sensor.Count=numel(sensor.Values);
energy=0;
for column=[1 2 3 4; 4 3 2 1]
    energy=energy+column(1)*column(2);
end
assert(energy==20);
state=0;
for k=1:4096
    state=0.95*state+k;
end
disp([sensor.Count energy state]);
