% A discrete two-input plant with a delayed return and proportional action.
Ts055 = 0.125;
G055 = ss([0.5 0; 0 0.25],eye(2),eye(2),zeros(2),Ts055);
H055 = ss(zeros(2),eye(2),eye(2),0.25*eye(2),Ts055);
F055 = feedback(G055,H055);
t055 = [0; 0.125; 0.25; 0.375];
r055 = [1 2; 3 4; 5 6; 7 8];
[Y055,Tout055,X055] = lsim(F055,r055,t055);
clear G055 H055 F055;
