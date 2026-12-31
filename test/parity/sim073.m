function sim073
% Compare raw event times rather than just samples of the relay output.
mdl='mfv_sim073';
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Variable-step','Solver','ode45','MaxStep','0.001', ...
    'RelTol','1e-9','AbsTol','1e-11','StopTime','2','SaveOutput','on', ...
    'SaveFormat','Dataset','OutputSaveName','yout','LimitDataPoints','off', ...
    'Decimation','1','EnableMultiTasking','off');
add_block('simulink/Sources/Clock',[mdl '/Time'], ...
    'Position',[20, 40, 111, 85]);
add_block('simulink/Discrete/Zero-Order Hold',[mdl '/Sample'], ...
    'SampleTime','[0.5 0.125]','Position',[170, 40, 261, 85]);
add_block('simulink/Math Operations/Gain',[mdl '/Scale'], ...
    'Gain','2','Position',[320, 40, 411, 85]);
add_block('simulink/Discrete/Unit Delay',[mdl '/Buffer'], ...
    'SampleTime','-1','InitialCondition','0','Position',[470, 40, 561, 85]);
add_block('simulink/Sources/Sine Wave',[mdl '/Carrier'], ...
    'SampleTime','0','Frequency','50.26548245743669','Amplitude','1','Bias','0','Phase','0','Position',[20, 220, 111, 265]);
add_block('simulink/Math Operations/Gain',[mdl '/Amplifier'], ...
    'Gain','2','Position',[170, 220, 261, 265]);
add_block('simulink/Discontinuities/Relay',[mdl '/Latch'], ...
    'OnSwitchValue','1','OffSwitchValue','-1','OnOutputValue','1','OffOutputValue','0','Position',[320, 220, 411, 265]);
add_block('simulink/Continuous/Integrator',[mdl '/Charge'], ...
    'InitialCondition','0','Position',[470, 305, 561, 350]);
add_block('simulink/Sinks/Out1',[mdl '/Delayed'], ...
    'Port','1','Position',[670, 40, 761, 85]);
add_block('simulink/Sinks/Out1',[mdl '/Sampled'], ...
    'Port','2','Position',[670, 130, 761, 175]);
add_block('simulink/Sinks/Out1',[mdl '/Contact'], ...
    'Port','3','Position',[670, 220, 761, 265]);
add_block('simulink/Sinks/Out1',[mdl '/Integral'], ...
    'Port','4','Position',[670, 310, 761, 355]);
add_line(mdl,'Time/1','Sample/1','autorouting','on');
add_line(mdl,'Sample/1','Scale/1','autorouting','on');
add_line(mdl,'Scale/1','Buffer/1','autorouting','on');
add_line(mdl,'Carrier/1','Amplifier/1','autorouting','on');
add_line(mdl,'Amplifier/1','Latch/1','autorouting','on');
add_line(mdl,'Latch/1','Charge/1','autorouting','on');
add_line(mdl,'Buffer/1','Delayed/1','autorouting','on');
add_line(mdl,'Sample/1','Sampled/1','autorouting','on');
add_line(mdl,'Latch/1','Contact/1','autorouting','on');
add_line(mdl,'Charge/1','Integral/1','autorouting','on');
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out=sim(mdl,'ReturnWorkspaceOutputs','on');
signals=out.get('yout');
raw=cell(4,1);
for k=1:4
    sig=signals.getElement(k);
    raw{k}=[sig.Values.Time(:) double(sig.Values.Data(:))];
    assert(all(isfinite(raw{k}),'all'));
end
events=raw{3}([false;diff(raw{3}(:,2))~=0],:);
assert(size(events,1)==32);
save([mdl '.mat'],'raw','events','-v7');
end
