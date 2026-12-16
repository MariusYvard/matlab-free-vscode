k=1:1600;
M=reshape(sin(k.*k+pass/16),40,40);
answer=svd(M);
