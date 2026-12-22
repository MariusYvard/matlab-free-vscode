% MATLAB Free extension. Two-channel feedback at 200 ms and 300 ms.
% The output is frozen between plant ticks. The return is sampled separately.
G056 = ss(0.5*eye(2),eye(2),eye(2),0.5*eye(2),0.2);
H056 = ss(zeros(2),eye(2),[0 0.25; 0.25 0],0.5*eye(2),0.3);
k056 = (0:12)';
t056 = 0.1*k056;
R056 = [1+k056, 2-k056];
x056 = [1;-1;2;4];
[Y056,T056,X056,V056] = mfv_multirate(G056,H056,R056,t056,x056);
disp(Y056);
