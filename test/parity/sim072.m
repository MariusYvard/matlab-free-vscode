function sim072
% Inherited delay and edge, plus a continuous dead-zone feedback loop.
mdl='mfv_sim072';
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode4','FixedStep','0.125', ...
    'StopTime','4','SaveTime','on','TimeSaveName','tout','SaveOutput','on', ...
    'SaveFormat','Dataset','OutputSaveName','yout','LimitDataPoints','off', ...
    'Decimation','1','EnableMultiTasking','off','AlgebraicLoopMsg','warning');
add_block('simulink/Sources/Step',[mdl '/Sample'], ...
    'Time','1','Before','0','After','3','SampleTime','0.5','Position',[20, 32, 118, 74]);
add_block('simulink/Math Operations/Gain',[mdl '/Scale'], ...
    'Gain','2','Position',[182, 32, 280, 74]);
add_block('simulink/Discrete/Unit Delay',[mdl '/Buffer'], ...
    'SampleTime','-1','InitialCondition','0','Position',[347, 32, 445, 74]);
add_block('simulink/Logic and Bit Operations/Detect Change',[mdl '/Detect'], ...
    'vinit','0','Position',[528, 110, 626, 152]);
add_block('simulink/Sources/Clock',[mdl '/Time'], ...
    'Position',[20, 222, 118, 264]);
add_block('simulink/Math Operations/Gain',[mdl '/Slope'], ...
    'Gain','2','Position',[182, 222, 280, 264]);
add_block('simulink/Sources/Constant',[mdl '/Offset'], ...
    'Value','4','SampleTime','inf','Position',[182, 307, 280, 349]);
add_block('simulink/Math Operations/Sum',[mdl '/Error'], ...
    'Inputs','+--','Position',[347, 222, 445, 264]);
add_block('simulink/Discontinuities/Dead Zone',[mdl '/Band'], ...
    'LowerValue','-1','UpperValue','1','Position',[528, 308, 626, 350]);
add_block('simulink/Math Operations/Gain',[mdl '/Feedback'], ...
    'Gain','2','Position',[347, 393, 445, 435]);
add_block('simulink/Sinks/Out1',[mdl '/Delayed'], ...
    'Port','1','Position',[756, 32, 854, 74]);
add_block('simulink/Sinks/Out1',[mdl '/Event'], ...
    'Port','2','Position',[756, 110, 854, 152]);
add_block('simulink/Sinks/Out1',[mdl '/Residual'], ...
    'Port','3','Position',[756, 222, 854, 264]);
add_block('simulink/Sinks/Out1',[mdl '/Corrected'], ...
    'Port','4','Position',[756, 308, 854, 350]);
add_line(mdl,'Sample/1','Scale/1','autorouting','on');
add_line(mdl,'Scale/1','Buffer/1','autorouting','on');
add_line(mdl,'Buffer/1','Detect/1','autorouting','on');
add_line(mdl,'Time/1','Slope/1','autorouting','on');
add_line(mdl,'Slope/1','Error/1','autorouting','on');
add_line(mdl,'Offset/1','Error/2','autorouting','on');
add_line(mdl,'Feedback/1','Error/3','autorouting','on');
add_line(mdl,'Error/1','Band/1','autorouting','on');
add_line(mdl,'Band/1','Feedback/1','autorouting','on');
add_line(mdl,'Buffer/1','Delayed/1','autorouting','on');
add_line(mdl,'Detect/1','Event/1','autorouting','on');
add_line(mdl,'Error/1','Residual/1','autorouting','on');
add_line(mdl,'Band/1','Corrected/1','autorouting','on');
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out=sim(mdl,'ReturnWorkspaceOutputs','on');
signals=out.get('yout');
grid=(0:32)'/8;
values=grid;
raw=cell(4,1);
for k=1:4
    sig=signals.getElement(k);
    times=sig.Values.Time(:);
    raw{k}=[times double(sig.Values.Data(:))];
    assert(times(1)==0 && times(end)==4 && all(diff(times)>0));
    values(:,k+1)=interp1(times,raw{k}(:,2),grid,'previous');
end
assert(all(isfinite(values),'all'));
assert(all(values(:,2)==6*(grid>=1.5)));
assert(all(values(:,3)==(grid>=1.5 & grid<2)));
assert(max(abs(values(:,4)+2*values(:,5)-(2*grid-4)))<1e-5);
save([mdl '.mat'],'raw','values','-v7');
end
