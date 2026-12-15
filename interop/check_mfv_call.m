function work = check_mfv_call(withMex)
% Run from MATLAB after adding interop/ to the path. Only our own fixtures
% are used. Keep the temporary directory for inspecting inputs and outputs.
    if nargin == 0
        withMex = false;
    end
    source = fullfile(fileparts(mfilename('fullpath')), '..', 'examples', 'extensions', 'hypot2.c');
    work = tempname;
    mkdir(work);
    previous = pwd;
    restoreFolder = onCleanup(@() cd(previous));
    cd(work);
    args = {3,4};
    save('input.mat','args','-v7');
    fid = fopen('mfvDistance.m','wt');
    assert(fid >= 0);
    fprintf(fid,'function y = mfvDistance(a,b)\ny = sqrt(a*a + b*b);\nend\n');
    fclose(fid);
    pcode('mfvDistance.m','-inplace');
    rehash;
    mfv_call(fullfile(work,'mfvDistance.p'),'input.mat','fromP.mat',1);
    result = load('fromP.mat','out1');
    assert(isequal(result.out1,5));
    if withMex
        mex('-R2018a','-output','mfvHypot',source);
        rehash;
        mfv_call(fullfile(work,['mfvHypot.' mexext]),'input.mat','fromMex.mat',1);
        result = load('fromMex.mat','out1');
        assert(isequal(result.out1,5));
    end
    fprintf('Verified MATLAB outputs in %s\n',work);
end
