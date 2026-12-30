function measure070
% Dynamic assignment in the same warmed MATLAB session, alternating two names.
expr = readlines("measure/cases.txt","EmptyLineRule","skip");
ids = readmatrix("measure/indices.txt");
refs = fileread("measure/refs.txt");
samples070 = zeros(numel(ids),31);
previous = warning;
restore = onCleanup(@()warning(previous));
warning('off','all');
last = 0;
a070=[]; b070=[];
for k=1:numel(ids)
    id = ids(k);
    first = id-mod(id-1,128);
    if last ~= first
        ref = load(fullfile(refs,sprintf('sweep066_%d.mat',first)));
        last = first;
    end
    expected = ref.(sprintf('r%d',id));
    commands = {char("a070="+expr(k)+";"),char("b070="+expr(k)+";")};
    for j=1:36
        command = commands{1+mod(j,2)};
        started = tic;
        try
            eval(command);
        catch problem
            fprintf('Case %d, %s\n', id, command);
            rethrow(problem);
        end
        elapsed = toc(started);
        if j>5
            samples070(k,j-5) = elapsed*1e6;
        end
    end
    for actual = {a070,b070}
        v = actual{1};
        assert(strcmp(class(v),class(expected)) && isequal(size(v),size(expected)));
        assert(isreal(v)==isreal(expected));
        if ~isequaln(v,expected)
            tol=2e-11;
            if isa(expected,'single')
                tol=3e-6;
            end
            assert(all(abs(v-expected)<=tol*(0.1+abs(expected)) | (isnan(v)&isnan(expected)),'all'));
        end
    end
    if mod(k,500)==0
        fprintf('MATLAB %d / %d\n',k,numel(ids));
    end
end
writematrix(samples070,'measure/matlab.csv');
end
