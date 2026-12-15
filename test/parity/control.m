plant=tf([1 2],[1 2 3]);
closed=feedback(plant,1);
t=0:0.01:2;
openStep=step(plant,t);
closedStep=step(closed,t);
pulse=impulse(plant,t);
model=ss([-1 0.6;-0.5 -1.5],[1 0.2;0.3 1],[1 0;0 1;1 -1],[0 0.2;0 0;-0.1 0]);
sampled=c2d(model,0.01);
[Ad,Bd,Cd,Dd]=ssdata(sampled);
u=[sin(t);cos(t)]';
[outputs,times,states]=lsim(sampled,u,t,[0.5;-0.2]);
clear plant closed model sampled
