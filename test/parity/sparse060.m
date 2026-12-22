function report = sparse060(S)
% Save MATLAB inputs and calculate the independent dense reference vectors.
% These small cases never multiply the billion-row matrix used in sparse059.
rows = [1 1 1 2 2 3 3 7 11 11 11 11];
cols = [1 2 5 1 4 3 6 6 1 2 5 6];
vals = [1 2 -1 -4 1 0.5 -0.25 3 9 2 1 -3];
T = sparse(rows,cols,vals,13,6);
U = complex(T,sparse(rows,cols,vals(end:-1:1),13,6));
matrices = struct('real060',S,'logical060',logical(S),'complex060',(1-1i)*S, ...
    'overlap060',T,'compound060',U);
save('products060.mat','-struct','matrices','-v7.3','-nocompression');
names = fieldnames(matrices);
report = struct();
for k = 1:numel(names)
    key = names{k};
    A = double(matrices.(key));
    n = size(A,2);
    pairs = cell(1,2);
    for mode = 1:2
        x = (1:n).';
        if mode == 2
            x = complex(x,(n:-1:1).');
        end
        y = A*x;
        pairs{mode} = struct('re',full(real(y)),'im',full(imag(y)));
    end
    report.(key) = pairs;
end
fprintf('Generated MATLAB references for %d sparse matrix-vector products\n',2*numel(names));
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
project = fullfile(root,'examples','project060');
previousPath = path;
cleanup = onCleanup(@() path(previousPath));
addpath(fullfile(project,'models'),fullfile(project,'shared'));
run(fullfile(project,'main060.m'));
fprintf('Verified MATLAB class inheritance across two source folders\n');
end
