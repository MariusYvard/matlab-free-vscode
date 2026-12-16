A=reshape(sin(1:16384),128,128);
B=reshape(cos(1:16384),128,128);
A(128,128)=pass/36;
answer=A*B;
