% Trois mesures pour deux paramètres. La matrice réduite conserve deux directions.
A=[3 1;1 4;2 -1];
[U,s,V]=svd(A,'econ','vector');
reconstruction=U*diag(s)*V';
disp(norm(A-reconstruction,'fro')<1e-10)
conditionnement=cond(A);
disp(abs(conditionnement-s(1)/s(2))<1e-10)
