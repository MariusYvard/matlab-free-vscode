A=reshape(sin(1:16384),128,128);
B=reshape(cos(1:16384),128,128);
A(3,41)=pass/36;
A(72,20)=-pass;
A(118,1)=pass/7;
answer=A*B;
