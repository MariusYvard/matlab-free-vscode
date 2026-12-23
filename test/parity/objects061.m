function objects061
% The CLI and the worker execute the same script and class definitions.
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
project = fullfile(root,'examples','project061');
previousPath = path;
cleanup = onCleanup(@() path(previousPath));
addpath(project);
run(fullfile(project,'main061.m'));
assert(isequal(values061,[12 20 60 10 10 32]));
assert(isequal(operators061,[-10 36 80 42 2]));
assert(isequal(flags061,logical([1 1 0 1])));
save('objects061.mat','values061','operators061','flags061','-v7');
fprintf('Verified value objects in nested MATLAB packages\n');
end
