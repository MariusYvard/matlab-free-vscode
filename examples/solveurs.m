% Résolution directe et gradient conjugué avec préconditionnement diagonal
A = sparse([4 -1 0; -1 4 -1; 0 -1 3]);
b = [1; 2; 3];
M = sparse(diag([4 4 3]));
x = A\b
[y,flag,relres,iter,resvec] = pcg(A,b,1e-10,15,M);
disp(y)
disp(relres)
plot(0:iter,resvec)
title('Norme du résidu')
