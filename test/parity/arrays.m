A=[4 1 -2;1 5 0;-2 0 6];
B=[2 -3;1 2;7 0];
solution=A\B;
singular=svd(B);
inverseB=pinv(B);
determinant=det(A);
productAB=A*B;
complexA=[1+2i -3i;2-1i 3+4i];
complexInverse=pinv(complexA);
gram=complexA'*complexA;
rounded=round([-2.75 1.25 0.0625],1);
rootscalar=fzero(@cos,[1 2]);
area=integral(@(x) exp(-x),0,1);

S=sparse([3 2 1 2 3],[2 1 1 1 2],[1+2i 7 4 -7 2],3,3);
sparseGram=full(S'*S+speye(3));
sparseRight=S*B;
sparseLeft=A*S;
[sparseI,sparseJ,sparseV]=find(S);
sparseSlice=full(S([3 1],[2 1]));
sparseFlags=[issparse(S) nnz(S) issparse(full(S))];
clear S

H=sparse([4 -1 0;-1 4 -1;0 -1 3]);
rhs=[1;2;3];
directSparse=H\rhs;
[cgSolution,cgFlag,cgRelative,cgIterations,cgHistory]=pcg(H,rhs,1e-10,15,sparse(diag([4 4 3])));
pivotMatrix=sparse([0 1+2i 2;2 -1 0;1 1 4]);
pivotSolution=mldivide(pivotMatrix,B);
rightSolution=B'/pivotMatrix;
[lowB,lowA]=butter(4,0.3);
[highB,highA]=butter(3,0.65,'high');
butterOutput=filter(lowB,lowA,[1 zeros(1,31)]);
clear H
clear pivotMatrix

[bpB,bpA]=butter(3,[0.2 0.6]);
[bsB,bsA]=butter(2,[0.25 0.65],'stop');
bpOut=filter(bpB,bpA,[1 zeros(1,31)]);
fsRoot=fsolve(@(x) [x(1)^2+x(2)-5;x(1)+x(2)^2-3],[1;1]);

[fitX,fitNorm,fitResidual]=lsqnonlin(@(u) [u(1)-1;u(2)-2;u(1)+u(2)-4],[0;0]);
