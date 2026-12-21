% Two coupled channels with a dynamic return path and nonzero feedthrough.
plant054 = ss([-2 0.4;0 -3],eye(2),[1 0;0.2 1],[0.1 0;0 0.05]);
reg054 = ss([-4 0;0 -5],[2 1;0 1],eye(2),[0.1 0.05;0 0.2]);
neg054 = feedback(plant054,reg054);
pos054 = feedback(plant054,reg054,1);
sample054 = feedback(c2d(plant054,0.05),c2d(reg054,0.05));
low054 = dcgain(neg054);
high054 = dcgain(pos054);
spec054 = freqresp(neg054,[0.25 1 4 16]);
disc054 = freqresp(sample054,[0.25 1 4 16]);
clear plant054 reg054 pos054 neg054 sample054
