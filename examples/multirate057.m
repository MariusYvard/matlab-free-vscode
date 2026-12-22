% MATLAB Free. Plant every 30 ms, controller every 40 ms.
% Hold each output at zero until its first update.
G057 = ss([0.45 0.1; -0.05 0.3],eye(2),[1 0;0 1;1 -1],[0.2 0;0 0.1;0.1 -0.2],0.03);
H057 = ss(0.125*eye(2),[0.2 0 0.2;0 0.25 -0.125],[0 0.5;0.25 0],[0.5 0 0.25;0.1 0.25 0.1],0.04);
k057 = (0:240)';
t057 = 0.01*k057;
R057 = [sin(0.03*k057),cos(0.05*k057)];
x057 = [1;-2;0.5;-0.25];
[Y057,T057,X057,V057] = mfv_multirate(G057,H057,R057,t057,x057,[0.01 0.02]);
[P057,Q057,S057,W057] = mfv_multirate(G057,H057,R057,t057,x057,[0.02 0.01],1);
clear G057 H057;
disp(Y057(1:8,:));
