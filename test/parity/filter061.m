function filter061
% Static coefficient sources on explicit ports, and a sampled rising reset.
mdl = 'mfv_filter061';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.01','StopTime','2','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout');
add_block('simulink/Sources/Step',[mdl '/Input'], ...
    'Time','0.25','Before','-0.5','After','1.75','SampleTime','0.01', ...
    'Position',[40 30 180 90]);
add_block('simulink/Sources/Constant',[mdl '/Num'], ...
    'Value','[0.5 0.25]','Position',[40 140 180 200]);
add_block('simulink/Sources/Constant',[mdl '/Den'], ...
    'Value','[1 -0.5 0.125]','Position',[40 250 180 310]);
add_block('simulink/Sources/Step',[mdl '/Reset'], ...
    'Time','0.42','Before','0','After','1','SampleTime','0.01', ...
    'Position',[40 360 180 420]);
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
FILTER061 = [out.get('tout') out.get('yout')];
assert(isequal(size(FILTER061),[201 2]) && all(isfinite(FILTER061),'all'));
assert(abs(FILTER061(43,2)-1.5)<1e-12);
save('filter061.mat','FILTER061','-v7');
end
