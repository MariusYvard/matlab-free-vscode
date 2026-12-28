B=reshape(1:12,4,3);
A=spdiags(B,[-1 0 2],6,4);
D=spdiags(B,[-1 0 2],4,6);
r1=full(A);
r2=full(D);
[r3,r4]=spdiags(A);
r5=spdiags(D,[-1 0 2 7]);
r6=full(spdiags(2,0,D));
r7=full(spdiags(B+1i,[-1 0 1],4,4));
assert(isequal(A,full(A),A));
assert(~isequal(A,D));
assert(~isequal([1 NaN],[1 NaN]));
assert(isequal(single(1),true,1));
assert(isequal(reshape(1:8,[2 2 2]),reshape(1:8,[2 2 2])));
clear A D B
