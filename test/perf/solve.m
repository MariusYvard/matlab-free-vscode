A=eye(48)+reshape(sin(1:2304),48,48)/64;
b=ones(48,1);
b(48)=pass;
answer=A\b;
