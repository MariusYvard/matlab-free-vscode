function sim071
% Two accumulator feedback loops under a common enable. No rate transition
% between loops. All transitions are off the slow clock's sample grid.
mdl='mfv_rates071';
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.125','StopTime','8','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Dataset','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1','EnableMultiTasking','off');
add_block('simulink/Math Operations/Sum',[mdl '/Gate'],'Inputs','4','Position',[190 75 225 220]);
times=[1.25 2.75 5.125 6.25];
for k=1:4
    name=['Edge' num2str(k)];
    y=40+70*(k-1);
    add_block('simulink/Sources/Step',[mdl '/' name],'Time',num2str(times(k)), ...
        'Before',num2str(double(k==1)),'After',num2str((-1)^k * double(k~=1)), ...
        'SampleTime','0.125','Position',[20 y 115 y+42]);
    add_line(mdl,[name '/1'],['Gate/' num2str(k)],'autorouting','on');
end
sub=[mdl '/Counters'];
add_block('built-in/SubSystem',sub,'Position',[385 280 500 390]);
add_block('built-in/EnablePort',[sub '/Run'],'StatesWhenEnabling','held','Position',[210 15 275 45]);
src=get_param([mdl '/Gate'],'PortHandles');
ports=get_param(sub,'PortHandles');
add_line(mdl,src.Outport(1),ports.Enable(1),'autorouting','on');
names={'Fast','Slow','Enabled'};
periods=[.125 .5];
initial=[2 -3];
for k=1:2
    n=names{k};
    y=110+170*(k-1);
    add_block('simulink/Sources/Constant',[sub '/Increment' n], ...
        'Value',num2str(2*k-1),'SampleTime','inf','Position',[25 y 120 y+42]);
    add_block('simulink/Math Operations/Sum',[sub '/Add' n],'Inputs','++','Position',[180 y 220 y+42]);
    add_block('simulink/Discrete/Unit Delay',[sub '/Hold' n], ...
        'SampleTime',num2str(periods(k)),'InitialCondition',num2str(initial(k)),'Position',[340 y 435 y+42]);
    add_block('built-in/Outport',[sub '/Output' n],'Port',num2str(k), ...
        'OutputWhenDisabled','held','InitialOutput','0','Position',[510 y 605 y+42]);
    add_line(sub,['Increment' n '/1'],['Add' n '/1'],'autorouting','on');
    add_line(sub,['Hold' n '/1'],['Add' n '/2'],'autorouting','on');
    add_line(sub,['Add' n '/1'],['Hold' n '/1'],'autorouting','on');
    add_line(sub,['Hold' n '/1'],['Output' n '/1'],'autorouting','on');
end
sources={'Counters/1','Counters/2','Gate/1'};
for k=1:3
    y=255+80*(k-1);
    add_block('simulink/Sinks/Out1',[mdl '/' names{k}],'Port',num2str(k),'Position',[655 y 750 y+42]);
    add_line(mdl,sources{k},[names{k} '/1'],'autorouting','on');
end
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out=sim(mdl,'ReturnWorkspaceOutputs','on');
signals=out.get('yout');
values=out.get('tout');
assert(isequal(values,(0:64)'/8));
raw=cell(3,1);
for k=1:3
    item=signals.getElement(k);
    times=item.Values.Time(:);
    raw{k}=[times double(item.Values.Data(:))];
    assert(times(1)==0 && times(end)==8 && all(diff(times)>0));
    values(:,k+1)=interp1(times,raw{k}(:,2),values(:,1),'previous');
end
assert(all(isfinite(values),'all'));
save([mdl '.mat'],'raw','values','-v7');
end
