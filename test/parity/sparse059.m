function sparse059
% The Node suite reproduces all eight exports byte for byte.
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
folder = fullfile(root,'test','fixtures','sparse059');
S057 = sparse([1 3 2 10],[1 1 3 7],[4 -2 5 7],10,7);
expected = struct('S057',S057,'gzip057',S057,'L057',logical(S057), ...
    'Z057',(1-1i)*S057,'zero',sparse(1000000000,3), ...
    'empty059',sparse(0,0),'noRows',sparse(0,3),'noCols',sparse(4,0));
names = fieldnames(expected);
% Retain MATLAB's own on-disk representation for independent inspection.
save('variants059.mat','-struct','expected','-v7.3','-nocompression');
report = struct();
for k = 1:numel(names)
    key = names{k};
    vars = load(fullfile(folder,[key '.mat']),key);
    A = vars.(key);
    B = expected.(key);
    assert(issparse(A) && strcmp(class(A),class(B)) && isequal(size(A),size(B)));
    assert(nnz(A)==nnz(B) && isequal(A,B));
    % Only visit the stored coefficients. Avoid creating a billion-row vector.
    coefficients = nonzeros(A);
    total = sum(double(coefficients));
    report.(key) = struct('shape',size(A),'nnz',nnz(A),'real',real(total), ...
        'imag',imag(total),'fro',norm(double(coefficients)),'norm1',norm(double(A),1));
    fprintf('Verified sparse export %s [%d x %d], nnz %d\n',key,size(A,1),size(A,2),nnz(A));
end
report.products = sparse060(S057);
fid = fopen('sparse059.json','w');
assert(fid >= 0);
cleanup = onCleanup(@() fclose(fid));
fprintf(fid,'%s',jsonencode(report));
run(fullfile(root,'examples','project059','main059.m'));
fprintf('Verified MATLAB class folder and property accessors\n');
end
