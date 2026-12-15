function mfv_call(target, inputFile, outputFile, outputCount)
% Optional external MATLAB-only adapter for a trusted function.
% Input MAT contains one cell array named args. Output contains out1, out2, ...
% This file is deliberately absent from the standalone VSIX.
    if nargin < 4
        outputCount = 1;
    end
    validateattributes(outputCount, {'numeric'}, {'scalar','integer','>=',1,'<=',16});
    [ok, info] = fileattrib(target);
    assert(ok && isscalar(info) && ~info.directory, 'Choose one existing file.');
    [folder, name, ext] = fileparts(info.Name);
    assert(isvarname(name) && (strcmpi(ext,'.p') || strcmpi(ext,['.' mexext])), ...
        'Expected a P-file or a MEX for this MATLAB platform.');
    assert(~isfile(outputFile) && ~isfolder(outputFile), 'Choose a new output file.');
    [~,~,suffix] = fileparts(outputFile);
    assert(strcmpi(suffix,'.mat'), 'Output must end in .mat');
    request = load(inputFile, 'args');
    assert(isfield(request,'args') && iscell(request.args), 'Input must contain args as a cell array.');
    assert(all(cellfun(@(v) isnumeric(v) || islogical(v) || ischar(v), request.args(:))), ...
        'Only numeric, logical and character arguments are supported.');
    original = pwd;
    restoreFolder = onCleanup(@() cd(original));
    cd(folder);
    resolved = which(name);
    assert(strcmp(resolved,info.Name), 'Another function shadows the selected file.');
    results = cell(1,outputCount);
    [results{:}] = feval(name, request.args{:});
    cd(original);
    reply = struct();
    for index = 1:outputCount
        v = results{index};
        assert((isnumeric(v) || islogical(v) || ischar(v)) && ~issparse(v), ...
            'Only full numeric, logical and character arrays can be exported.');
        reply.(sprintf('out%d',index)) = v;
    end
    assert(~isfile(outputFile) && ~isfolder(outputFile), 'Output already exists.');
    save(outputFile,'-struct','reply','-v7');
end
