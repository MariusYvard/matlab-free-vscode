function filter064
% Record 14 irregular sample hits, two resets and a live initial state.
mdl = 'mfv_filter064';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.01','StopTime','2','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');
ticks = [4 12 19 31 50 56 73 85 102 126 139 152 181 194];
sumlib = 'simulink/Math Operations/Sum';
add_block(sumlib,[mdl '/Schedule'],'Inputs','14','IconShape','rectangular', ...
    'Position',[225 30 270 910]);
for k = 1:numel(ticks)
    name = ['Hit' num2str(k)];
    delta = 2*(-1)^(k-1);
    if k==1, delta=1; end
    step(mdl,name,ticks(k)/100,0,delta,30,25+65*(k-1));
    add_line(mdl,[name '/1'],['Schedule/' num2str(k)],'autorouting','on');
end
step(mdl,'Signal',.28,-.5,1.75,355,60);
step(mdl,'ResetA',.65,0,1,355,162);
step(mdl,'ResetB',1.07,0,-1,355,264);
step(mdl,'ResetC',1.45,0,1,355,366);
step(mdl,'StateA',.60,1,-2,355,468);
step(mdl,'StateB',1.38,0,2.75,355,570);
add_block(sumlib,[mdl '/Restart'],'Inputs','3','IconShape','rectangular','Position',[550 175 600 390]);
add_block(sumlib,[mdl '/State'],'Inputs','2','IconShape','rectangular','Position',[550 460 600 620]);
for k = 1:3
    add_line(mdl,['Reset' char(64+k) '/1'],['Restart/' num2str(k)],'autorouting','on');
end
add_line(mdl,'StateA/1','State/1','autorouting','on');
add_line(mdl,'StateB/1','State/2','autorouting','on');
sub = [mdl '/Burst'];
add_block('built-in/SubSystem',sub,'Position',[740 230 940 500]);
names = {'Input','Reset','Initial'};
for k = 1:numel(names)
    y = 70+80*(k-1);
    add_block('built-in/Inport',[sub '/' names{k}],'Port',num2str(k),'Position',[50 y 100 y+35]);
end
add_block('built-in/TriggerPort',[sub '/Edge'],'TriggerType','either','Position',[225 15 290 45]);
filter = add_block('simulink/Discrete/Discrete Filter',[sub '/Recursive'], ...
    'FilterStructure','Direct form II','SampleTime','-1','Numerator','[0.5 0.25]', ...
    'Denominator','[1 -0.5]','Position',[215 85 380 260]);
set_param(filter,'ExternalReset','Rising','InitialStatesSource','Input port');
add_block('built-in/Outport',[sub '/Output'],'InitialOutput','0', ...
    'OutputWhenDisabled','held','Position',[485 130 535 165]);
for k=1:3
    add_line(sub,[names{k} '/1'],['Recursive/' num2str(k)],'autorouting','on');
end
add_line(sub,'Recursive/1','Output/1','autorouting','on');
add_block('simulink/Sinks/Out1',[mdl '/Filtered'],'Port','1','Position',[1030 320 1130 360]);
add_block('simulink/Sinks/Out1',[mdl '/Strobe'],'Port','2','Position',[1030 735 1130 775]);
sources = {'Signal','Restart','State'};
for k=1:3
    add_line(mdl,[sources{k} '/1'],['Burst/' num2str(k)],'autorouting','on');
end
clock = get_param([mdl '/Schedule'],'PortHandles');
ports = get_param(sub,'PortHandles');
add_line(mdl,clock.Outport(1),ports.Trigger(1),'autorouting','on');
add_line(mdl,'Burst/1','Filtered/1','autorouting','on');
add_line(mdl,'Schedule/1','Strobe/1','autorouting','on');
file = fullfile(pwd,[mdl '.slx']);
save_system(mdl,file);
close_system(mdl,0);
load_system(file);
out = sim(mdl,'ReturnWorkspaceOutputs','on');
FILTER064 = [out.get('tout') out.get('yout')];
assert(isequal(size(FILTER064),[201 3]) && all(isfinite(FILTER064),'all'));
assert(isequal(find(diff(FILTER064(:,3)))',ticks));
assert(abs(FILTER064(74,2)+.125)<1e-12 && abs(FILTER064(153,2)-1.25)<1e-12);
save('filter064.mat','FILTER064','-v7');
end

function step(mdl,name,time,before,after,x,y)
add_block('simulink/Sources/Step',[mdl '/' name],'Time',num2str(time), ...
    'Before',num2str(before),'After',num2str(after),'SampleTime','0.01', ...
    'Position',[x y x+115 y+48]);
end
