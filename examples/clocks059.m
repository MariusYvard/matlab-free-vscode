% MATLAB Free. Plant every 30 ms, controller every 40 ms.
% Hold each output at zero until its first update.
G059 = ss([0.45 0.1; -0.05 0.3],eye(2),[1 0;0 1;1 -1],[0.2 0;0 0.1;0.1 -0.2],0.03);
H059 = ss(0.125*eye(2),[0.2 0 0.2;0 0.25 -0.125],[0 0.5;0.25 0],[0.5 0 0.25;0.1 0.25 0.1],0.04);
k059 = (0:240)';
t059 = 0.01*k059;
R059 = [sin(0.03*k059),cos(0.05*k059)];
x059 = [1;-2;0.5;-0.25];
% Reference every 50 ms, starting at 20 ms. Interrupt each clock in turn.
% Actions by column: plant, controller, reference. -2 pauses, +2 resumes.
e059 = [0.005 0 0 1;0.015 -2 0 0;0.04 0 1 1;0.07 2 -2 0;0.085 0 0 -2;0.13 0 2 0;0.14 1 1 0;0.17 0 0 2;0.22 -1 0 -1;0.275 1 0 1;0.278 1 1 0;0.31 -2 -2 -2;0.41 2 2 2;2.4 1 1 1];
[Y059,T059,X059,V059,N059] = mfv_multirate(G059,H059,R059,t059,x059,[0.01 0.02],-1,e059,[0.05 0.02]);
clear G059 H059;
disp(N059(1:20,:));
