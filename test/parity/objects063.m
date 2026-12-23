function objects063
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
project = fullfile(root,'examples','project063');
previousPath = path;
cleanup = onCleanup(@() path(previousPath));
addpath(project);
run(fullfile(project,'main063.m'));
assert(isequal(initial063,[16 29 15 55]));
assert(isequal(args063,[99 3 7 5 11 88]));
assert(isequal(swapped063,[11 5 5 11]));
assert(isequal(changed063,[11 5 7 3]));
assert(isequal(final063,[22 21 18 25]));
assert(isequal(flags063,logical([1 1 1 1])));
assert(isequal(growth063,[8 0 0 9 0 4 1]));
save('objects063.mat','initial063','args063','swapped063','changed063','final063','flags063','growth063','-v7');
fprintf('Verified subclass constructors, access lists and array mutations with MATLAB\n');
end
