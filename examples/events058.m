% MATLAB Free. Plant every 30 ms, controller every 40 ms.
% Hold each output at zero until its first update.
G058 = ss([0.45 0.1; -0.05 0.3],eye(2),[1 0;0 1;1 -1],[0.2 0;0 0.1;0.1 -0.2],0.03);
H058 = ss(0.125*eye(2),[0.2 0 0.2;0 0.25 -0.125],[0 0.5;0.25 0],[0.5 0 0.25;0.1 0.25 0.1],0.04);
k058 = (0:240)';
t058 = 0.01*k058;
R058 = [sin(0.03*k058),cos(0.05*k058)];
x058 = [1;-2;0.5;-0.25];
% Each row specifies time, plant action and controller action.
% -1 suppresses a periodic tick, 0 leaves it alone, +1 forces a sample.
events058 = [0.005 1 0;0.007 0 1;0.01 -1 0;0.035 1 1;0.06 0 -1;0.10 1 1;0.19 -1 1;0.615 0 1;2.4 1 1];
[Y058,T058,X058,V058] = mfv_multirate(G058,H058,R058,t058,x058,[0.01 0.02],-1,events058);
clear G058 H058;
disp(Y058(1:8,:));
