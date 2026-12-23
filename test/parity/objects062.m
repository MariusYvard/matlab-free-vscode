function objects062
% Keep references and invalid objects out of the numeric MAT comparison.
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
project = fullfile(root,'examples','project062');
previousPath = path;
cleanup = onCleanup(@() path(previousPath));
addpath(project);
run(fullfile(project,'main062.m'));
assert(isequal(values062,[3 7 5 11]));
assert(isequal(copies062,[3 13 5 3]));
assert(isequal(summary062,[3 7 26 24 3 1 19]));
assert(isequal(handles062,[15 15 15 22 15]));
assert(isequal(identity062,logical([1 1 1 1])));
assert(isequal(valid062,logical([0 0 1 0])));
save('objects062.mat','values062','copies062','summary062','handles062','identity062','valid062','-v7');
fprintf('Verified object arrays, aliases and handle invalidation with MATLAB\n');
end
