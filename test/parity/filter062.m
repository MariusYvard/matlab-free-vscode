function filter062
% Independent changes to numerator and denominator with sampled state reset.
mdl = 'mfv_filter062';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.01','StopTime','2','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout');
add_block('simulink/Sources/Step',[mdl '/Input'], ...
    'Time','0.25','Before','-0.5','After','1.75','SampleTime','0.01', ...
    'Position',[40 30 180 90]);
add_block('simulink/Sources/Step',[mdl '/B0'], ...
    'Time','0.32','Before','0.5','After','0.75','SampleTime','0.01','Position',[40 120 160 165]);
add_block('simulink/Sources/Constant',[mdl '/B1'], ...
    'Value','0.25','SampleTime','0.01','Position',[40 200 160 245]);
add_block('simulink/Sources/Constant',[mdl '/A0'], ...
    'Value','1','SampleTime','0.01','Position',[40 280 160 325]);
add_block('simulink/Sources/Step',[mdl '/A1'], ...
    'Time','0.75','Before','-0.5','After','0.25','SampleTime','0.01','Position',[40 360 160 405]);
add_block('simulink/Sources/Constant',[mdl '/A2'], ...
    'Value','0.125','SampleTime','0.01','Position',[40 440 160 485]);
add_block('simulink/Signal Routing/Mux',[mdl '/Num'], ...
    'Inputs','2','Position',[235 125 250 235]);
add_block('simulink/Signal Routing/Mux',[mdl '/Den'], ...
    'Inputs','3','Position',[235 320 250 430]);
add_line(mdl,'B0/1','Num/1','autorouting','on');
add_line(mdl,'B1/1','Num/2','autorouting','on');
add_line(mdl,'A0/1','Den/1','autorouting','on');
add_line(mdl,'A1/1','Den/2','autorouting','on');
add_line(mdl,'A2/1','Den/3','autorouting','on');
add_block('simulink/Sources/Step',[mdl '/Reset'], ...
    'Time','0.42','Before','0','After','1','SampleTime','0.01', ...
    'Position',[40 540 180 600]);
filter = add_block('simulink/Discrete/Discrete Filter',[mdl '/Recursive'], ...
    'FilterStructure','Direct form II','SampleTime','0.01','Position',[350 110 530 360]);
set_param(filter,'a0EqualsOne','on');
set_param(filter,'NumeratorSource','Input port','DenominatorSource','Input port', ...
    'ExternalReset','Rising','InitialStates','[1 -2]');
add_block('simulink/Sinks/Out1',[mdl '/Filtered'],'Port','1','Position',[690 210 790 260]);
sources = {'Input','Num','Den','Reset'};
for k = 1:4
    add_line(mdl,[sources{k} '/1'],['Recursive/' num2str(k)],'autorouting','on');
end
add_line(mdl,'Recursive/1','Filtered/1','autorouting','on');
file = fullfile(pwd,[mdl '.slx']);
save_system(mdl,file);
close_system(mdl,0);
load_system(file);
out = sim(mdl,'ReturnWorkspaceOutputs','on');
FILTER062 = [out.get('tout') out.get('yout')];
assert(isequal(size(FILTER062),[201 2]) && all(isfinite(FILTER062),'all'));
assert(abs(FILTER062(43,2)-2.125)<1e-12);
save('filter062.mat','FILTER062','-v7');
end
