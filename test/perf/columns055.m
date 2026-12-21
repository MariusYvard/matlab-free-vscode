A=reshape(sin(1:12288),96,128);
B=reshape(cos(1:10240),128,80);
B(11,7)=pass/11;
B(73,51)=-pass;
B(14,79)=pass/2;
answer=A*B;
