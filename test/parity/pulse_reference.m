function pulse_reference
mdl = 'mfv_pulse';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode4','FixedStep','0.01','StopTime','2');
add_block('simulink/Sources/Pulse Generator',[mdl '/Input'],'PulseType','Time based', ...
    'Amplitude','3','Period','0.4','PulseWidth','25','PhaseDelay','0.05');
add_block('simulink/Sinks/To Workspace',[mdl '/Data'],'VariableName','recorded','SampleTime','0.01','SaveFormat','Array','MaxDataPoints','inf');
add_line(mdl,'Input/1','Data/1');
save_system(mdl,fullfile(pwd,'mfv_pulse.slx'));
out = sim(mdl,'ReturnWorkspaceOutputs','on');
pulses = out.get('recorded');
assert(numel(pulses)==201 && nnz(pulses)==50);
save('pulse_output.mat','pulses','-v7');
end
