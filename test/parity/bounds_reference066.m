function bounds_reference066
% Compare actual assignments, including shape checks and unchanged state on rejection.
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
previous = path;
cleanup = onCleanup(@() path(previous));
addpath(fullfile(root,'examples','project066'));
cases = readlines('limits066.txt','EmptyLineRule','skip');
status = false(size(cases));
for i = 1:numel(cases)
    h = Limits066();
    key = extractBefore(cases(i),' ');
    input = extractAfter(cases(i),' ');
    assert(~isempty(regexp(input,'^[0-9eE+.; NaInf\[\]-]+$','once')));
    if input=="[]"
        value = [];
    elseif startsWith(input,"[")
        value = sscanf(char(replace(extractBetween(input,2,strlength(input)-1),';',' ')), '%f');
        if ~contains(input,";")
            value = value.';
        end
    else
        value = str2double(input);
    end
    assert(~isempty(value) || input=="[]");
    old = h.(key);
    try
        h.(key) = value;
        status(i) = true;
    catch
        assert(isequaln(h.(key),old));
    end
end
writelines(string(double(status)),'limits066-status.txt');
fprintf('Property validation: %d assignments, %d accepted\n',numel(status),nnz(status));
end
