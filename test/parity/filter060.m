function filter060
% Build the independent reference entirely in Simulink, then close and
% reload the SLX that the Rust model importer will receive.
mdl = 'mfv_filter060';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.01','StopTime','2','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout');
add_block('simulink/Sources/Step',[mdl '/Input'], ...
    'Time','0.25','Before','-0.5','After','1.75','SampleTime','0.01', ...
    'Position',[35 115 145 170]);
add_block('simulink/Discrete/Discrete Filter',[mdl '/Recursive'], ...
    'FilterStructure','Direct form II','Numerator','[0.5 0.25]', ...
    'Denominator','[2 -1 0.25]','InitialStates','[1 -2]', ...
    'SampleTime','0.01','Position',[220 100 370 185]);
add_block('simulink/Discrete/Discrete Filter',[mdl '/Delayed'], ...
    'FilterStructure','Direct form II','Numerator','[0 0.5 0.25 0.125]', ...
    'Denominator','[1 -0.125]','InitialStates','[0.25 -0.125 0.5]', ...
    'SampleTime','0.01','Position',[475 185 625 270]);
add_block('simulink/Sinks/Out1',[mdl '/First'],'Port','1','Position',[730 60 810 100]);
add_block('simulink/Sinks/Out1',[mdl '/Second'],'Port','2','Position',[730 205 810 245]);
add_line(mdl,'Input/1','Recursive/1','autorouting','on');
add_line(mdl,'Recursive/1','First/1','autorouting','on');
add_line(mdl,'Recursive/1','Delayed/1','autorouting','on');
add_line(mdl,'Delayed/1','Second/1','autorouting','on');
file = fullfile(pwd,[mdl '.slx']);
save_system(mdl,file);
close_system(mdl,0);
load_system(file);
out = sim(mdl,'ReturnWorkspaceOutputs','on');
FILTER060 = [out.get('tout') out.get('yout')];
assert(isequal(size(FILTER060),[201 3]) && all(isfinite(FILTER060),'all'));
assert(max(abs(FILTER060(:,1)-(0:200)'*0.01)) < 1e-12);
assert(max(abs(FILTER060(1,2:3)-[0.5 0.15625])) < 1e-12);
fprintf('Simulink %s, final values %.9g %.9g\n',mdl,FILTER060(end,2:3));
save('filter060.mat','FILTER060','-v7');
end
