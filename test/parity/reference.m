function reference
% Fixed inputs only. No project hooks, user paths or external model files.
fprintf('MATLAB %s on %s\n', version, computer);
for group = ["arrays","spectrum","control","tensor","dsp","imaging","timefreq","svd_forms","spectral_norm","spectral_cycle","norm_lanes","norm_scale","derivatives","coordinates","systems","orientations","cumulative","reductions","scripts046","scripts047","scripts049","scripts050","scripts051","scripts052","loops053","scripts053","feedback054","scripts054","feedback055","spectral055"]
    generate(group);
end
A = reshape(1:80,10,8);
Z = complex(A,-A);
save('preview049.mat','A','-v7.3','-nocompression');
save('compressed049.mat','A','-v7');
A = reshape(1:4194312,524289,8);
save('complex054.mat','Z','A','-v7.3','-nocompression');
C={A(1:2,1:3),single(7);logical(1),Z};
save('cells055.mat','C','-v7.3');
N = {C,'rpm'};
T = 'rpm';
save('nested056.mat','N','T','-v7.3','-nocompression');
S057 = sparse([1 3 2 10],[1 1 3 7],[4 -2 5 7],10,7);
Z057 = (1-1i)*S057;
record057 = struct('samples',reshape(1:6,2,3),'config',struct('gain',single(7)));
save('data057.mat','S057','Z057','record057','-v7.3','-nocompression');
root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
% The Node suite reproduces this sparse v7.3 file byte for byte.
export058 = load(fullfile(root,'test','fixtures','sparse058.mat'),'Z057');
assert(issparse(export058.Z057) && ~isreal(export058.Z057) && isequal(export058.Z057,Z057));
fprintf('MATLAB verified MATLAB Free sparse complex v7.3 export\n');
results = runtests(fullfile(root,'examples','tests','testLength056.m'));
assert(numel(results)==2 && all([results.Passed]));
clear C
save('large050.mat','A','-v7.3','-nocompression');
save('chunks050.mat','A','-v7.3');
dynamic;
ramp_reference;
pulse_reference;
deadzone_reference;
mdl = 'mfv_decay';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode4','FixedStep','0.01','StopTime','2');
add_block('simulink/Sources/Constant',[mdl '/Input'],'Value','3');
add_block('simulink/Continuous/Transfer Fcn',[mdl '/Plant'],'Numerator','[1]','Denominator','[1 2]');
add_block('simulink/Sinks/To Workspace',[mdl '/Data'],'VariableName','recorded','SaveFormat','Array','MaxDataPoints','inf');
add_line(mdl,'Input/1','Plant/1');
add_line(mdl,'Plant/1','Data/1');
save_system(mdl,fullfile(pwd,'mfv_decay.slx'));
out = sim(mdl,'ReturnWorkspaceOutputs','on');
recorded = out.get('recorded');
gridTime = out.get('tout');
assert(numel(recorded)==201);
save('simulation.mat','gridTime','recorded','-v7');
end

function generate(group)
run(char(group + ".m"));
save(char(group + ".mat"),'-v7');
end
