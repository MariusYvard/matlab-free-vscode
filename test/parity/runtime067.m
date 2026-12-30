function runtime067
% Execute the same project files as the VSIX worker, with no generated code.
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
previous = path;
cleanup = onCleanup(@() path(previous));
addpath(fullfile(root,'examples','project067'));
% Scripts populate the caller workspace. Resolve these names as variables
% before MATLAB parses indexing such as series(:) alongside toolbox APIs.
series = [];
groups = [];
sensor = [];
alias = [];
adjusted = [];
observed = [];
main067;
weights067;
assert(isequal(size(series),[256 8]) && all(isfinite(series),'all'));
assert(isequal(size(groups),[32 4]) && all(isfinite(groups),'all'));
assert(route067(6,2)==3);
reference.release = version('-release');
reference.shape = size(series);
reference.repeatingShape = size(groups);
reference.classes = {class(sensor.Gain),class(adjusted),class(observed),class(series)};
% Preserve each binary64 value and the MATLAB column order through JSON.
reference.columnMajorHex = cellstr(num2hex(series(:)));
reference.repeatingHex = cellstr(num2hex(groups(:)));
cases = {
    'input-size',      @() readout067([1 2])
    'input-nan',       @() readout067(NaN)
    'input-infinite',  @() readout067(Inf)
    'input-complex',   @() readout067(1+2i)
    'gain-zero',       @() readout067(2,0)
    'gain-negative',   @() readout067(2,-1)
    'bias-size',       @() readout067(2,1,[3 4])
    'bias-nan',        @() readout067(2,1,NaN)
    'output-overflow', @() readout067(1e38,10)
    'method-size',     @() sensor.record([3 4])
    'method-nan',      @() sensor.record(NaN)
    'method-weight',   @() alias.record(2,-1)
    'property-size',   @() setGain(sensor,[1 2])
    'property-zero',   @() setGain(sensor,0)
    'property-nan',    @() setGain(sensor,NaN)
    'missing-input',   @() readout067()
    'extra-input',     @() readout067(1,2,3,4)
    'partial-pair',    @() weighted067(2,1.5)
    'pair-gain',       @() weighted067(2,-1,2)
    'pair-size',       @() weighted067(2,[1 2],3)
    'pair-reading',    @() weighted067(2,2,Inf)
};
before = [double(sensor.Gain) sensor.Total];
ids = cell(size(cases,1),1);
for j = 1:size(cases,1)
    try
        % Request the output to trigger arguments (Output) validation.
        unused = cases{j,2}(); %#ok<NASGU>
    catch failure
        ids{j} = failure.identifier;
    end
    assert(~isempty(ids{j}),'Unexpected acceptance of %s',cases{j,1});
    assert(isequal(before,[double(alias.Gain) alias.Total]));
end
reference.rejected = cases(:,1);
reference.identifiers = ids;
destination = fullfile(fileparts(mfilename('fullpath')),'runtime067.json');
fid = fopen(destination,'w');
assert(fid>=0);
closeFile = onCleanup(@() fclose(fid));
fprintf(fid,'%s\n',jsonencode(reference));
fprintf('Runtime contracts: %d values, %d rejected calls\n',numel(series)+numel(groups),numel(ids));
end

function value = setGain(sensor,value)
sensor.Gain = value;
end
