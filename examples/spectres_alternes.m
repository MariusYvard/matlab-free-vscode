% Comparer deux états du même système, puis modifier une seule entrée.
k=1:400;
A=reshape(sin(k.^2),20,20);
B=A+0.25*eye(20);
sA=svd(A);
sB=svd(B);
disp(abs(norm(A)-sA(1))<1e-10)
disp(abs(norm(B)-sB(1))<1e-10)
A(7,3)=A(7,3)+8;
sModifie=svd(A);
disp(norm(sModifie-sA,Inf)>1e-6)
