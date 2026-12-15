function deadzone_reference
mdl = 'mfv_deadzone';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode4','FixedStep','0.01','StopTime','2');
add_block('simulink/Sources/Ramp',[mdl '/Input'],'slope','-2','start','0.25','InitialOutput','3');
add_block('simulink/Discontinuities/Dead Zone',[mdl '/Band'],'LowerValue','-0.25','UpperValue','1.25');
add_block('simulink/Sinks/To Workspace',[mdl '/Data'],'VariableName','recorded','SaveFormat','Array','MaxDataPoints','inf');
add_line(mdl,'Input/1','Band/1');
add_line(mdl,'Band/1','Data/1');
save_system(mdl,fullfile(pwd,'mfv_deadzone.slx'));
out = sim(mdl,'ReturnWorkspaceOutputs','on');
band = out.get('recorded');
assert(numel(band)==201 && abs(band(1)-1.75)<1e-8 && abs(band(end)+0.25)<1e-8);
save('deadzone_output.mat','band','-v7');
end
