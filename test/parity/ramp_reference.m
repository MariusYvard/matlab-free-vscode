function ramp_reference
mdl = 'mfv_ramp';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode4','FixedStep','0.01','StopTime','2');
add_block('simulink/Sources/Ramp',[mdl '/Input'],'slope','-2','start','0.25','InitialOutput','3');
add_block('simulink/Continuous/Integrator',[mdl '/Integral'],'InitialCondition','-1');
add_block('simulink/Sinks/To Workspace',[mdl '/Data'],'VariableName','recorded','SaveFormat','Array','MaxDataPoints','inf');
add_line(mdl,'Input/1','Integral/1');
add_line(mdl,'Integral/1','Data/1');
save_system(mdl,fullfile(pwd,'mfv_ramp.slx'));
out = sim(mdl,'ReturnWorkspaceOutputs','on');
rampArea = out.get('recorded');
assert(numel(rampArea)==201 && abs(rampArea(end)-1.9375)<1e-8);
save('ramp_output.mat','rampArea','-v7');
end
