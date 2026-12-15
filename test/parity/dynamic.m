function dynamic
% Exercise the library block directly and retain its native SLX representation.
load_system('simulink');
mdl = 'mfv_limits';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode4','FixedStep','0.01','StopTime','2');
add_block('simulink/Sources/Clock',[mdl '/Time']);
add_block('simulink/Sources/Constant',[mdl '/High'],'Value','1.25');
add_block('simulink/Sources/Constant',[mdl '/Low'],'Value','0.25');
src = find_system('simulink/Discontinuities','SearchDepth',1,'RegExp','on','Name','^Saturation\s+Dynamic$');
assert(~isempty(src));
add_block(src{1},[mdl '/Limit']);
add_block('simulink/Sinks/To Workspace',[mdl '/Data'],'VariableName','recorded','SaveFormat','Array','MaxDataPoints','inf');
add_line(mdl,'High/1','Limit/1');
add_line(mdl,'Time/1','Limit/2');
add_line(mdl,'Low/1','Limit/3');
add_line(mdl,'Limit/1','Data/1');
save_system(mdl,fullfile(pwd,'mfv_limits.slx'));
out = sim(mdl,'ReturnWorkspaceOutputs','on');
limited = out.get('recorded');
assert(numel(limited)==201 && abs(limited(1)-0.25)<1e-10 && abs(limited(end)-1.25)<1e-10);
save('limits_output.mat','limited','-v7');
end
