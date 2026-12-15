% Assemblage par triplets. Les deux contributions en (2,1) se compensent.
S=sparse([3 2 1 2 3],[2 1 1 1 2],[1+2i 7 4 -7 2],3,3);
K=S'*S+speye(3);
x=[1;2;3];
y=K*x;
[i,j,v]=find(K);
disp(full(K))
disp(y)
