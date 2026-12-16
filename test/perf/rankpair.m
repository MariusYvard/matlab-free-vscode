k=1:1600;
M=reshape(sin(k.*k+pass/16),40,40);
s=svd(M);
answer=[s;rank(M)];
