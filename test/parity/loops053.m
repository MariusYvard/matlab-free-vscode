% Cascaded and closed two-channel systems with a direct path.
plant053=ss([-2 0.4;0 -3],eye(2),[1 0;0.2 1],[0.1 0;0 0.05]);
stage053=ss([-4 0;0 -5],[2 1;0 1],eye(2),zeros(2));
cascade053=series(plant053,stage053);
closed053=feedback(plant053,[0.3 0.1;0.2 0.5]);
static053=dcgain(cascade053);
return053=dcgain(closed053);
omega053=[0.1 1 4 20];
response053=freqresp(closed053,omega053);
chain053=freqresp(cascade053,omega053);
clear plant053 stage053 cascade053 closed053
