function algebra073(outputFile)
% Replay real, finite, dense problems in both floating-point classes.
% Capture intermediates alongside the user-visible answers. No scoring here.
if nargin==0
    outputFile=fullfile(fileparts(mfilename('fullpath')),'algebra073.mat');
end
seedColumns={ [1;2;4], [1;3;5], [1;2;4;8], [2;3;7], [4;2;-3], ...
    [3;5;7], [1;2;3], [3;1;4], [1;2;5], [5;3;1], ...
    [0;2;5], [-1;3;5], [7;-9;2], [1;3;5;7], [1;2;3;4], ...
    [1;3;5;7;9], [3;-1;4;-1;5;-9], [1;2;4;8;16;32;64], ...
    [2;3;5;7;11;13;17;19], [1;3;5;7;9;11;13;15;17] };
blocks=cell(1,40);
for k=1:numel(seedColumns)
    x=seedColumns{k};
    blocks{k}=[x 2*x];
end
for k=1:8
    perturb=[0,1e-13,1e-9,1e-5,1e-3,1e-1,-1e-12,-1e-6];
    blocks{20+k}=[1 1;1 1+perturb(k)];
end
for k=1:6
    blocks{28+k}=seedColumns{k}*[1 2 3];
end
blocks{35}=[3;1;4]*[1 2 3];
blocks{36}=[4;1;3]*[1 2 3];
blocks{37}=[1 1 4;2 3 6;5 5 7];
blocks{38}=[1 2 3;4 5 6;7 8 9];
blocks{39}=[3 2 5;1 7 11;4 -2 17;2 3 -8];
blocks{40}=[1 3 5;2 6 10];
matrix=cell(80,1); q=matrix; r=matrix; sig=matrix; cond2=matrix; inverse=matrix;
for k=1:numel(matrix)
    a=blocks{mod(k-1,numel(blocks))+1};
    if k>numel(blocks), a=single(a); end
    matrix{k}=a;
    [q{k},r{k}]=qr(a,0);
    sig{k}=svd(a);
    cond2{k}=cond(a);
    inverse{k}=pinv(a);
end
coeffs={ [1 -4 6 -4 1], [1 4 6 4 1], [1 -8 24 -32 16], ...
    [1 -2 1.5 -.5 .0625], [1 -12 54 -108 81], [1 -3 3 -1], ...
    [1 -5 10 -10 5 -1], [1 -6 15 -20 15 -6 1], [1 0 -2 0 1], ...
    [1 0 2 0 1], [1 -4 6 -4 1.00001], [1 -4 6 -4 .99999], ...
    [1 -3 1 4 -2 1 4 -8], [1 0 1 0 2 0 4 0 1], [1 -1 4 -5 3 1 7] };
p=cell(30,1); rootsOut=p; balanced=p; eigOut=p; schurOut=p;
for k=1:numel(p)
    a=coeffs{mod(k-1,numel(coeffs))+1};
    if k>numel(coeffs), a=single(a); end
    p{k}=a;
    rootsOut{k}=roots(a);
    b=balance(compan(a));
    balanced{k}=b;
    eigOut{k}=eig(b,'nobalance');
    [~,schurOut{k}]=schur(b,'real');
end
releaseInfo=version;
blasInfo=version('-blas');
lapackInfo=version('-lapack');
save(outputFile,'matrix','q','r','sig','cond2','inverse','p','rootsOut','balanced','eigOut','schurOut','releaseInfo','blasInfo','lapackInfo','-v7');
fprintf('algebra073: %d matrices, %d polynomials\n',numel(matrix),numel(p));
end
