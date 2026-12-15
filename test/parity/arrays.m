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
