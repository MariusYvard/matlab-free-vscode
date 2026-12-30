function sim070
mdl='mfv_loop070';
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','FixedStep','0.125','StopTime','8', ...
    'SaveTime','on','TimeSaveName','tout','SaveOutput','on','SaveFormat','Dataset', ...
    'OutputSaveName','yout','LimitDataPoints','off','Decimation','1');
    set_param(mdl,'Solver','ode4','AlgebraicLoopMsg','warning');
    add_block('simulink/Sources/Step',[mdl '/Reference'],'Position',[40 65 105 120],'Time','1','Before','-1.75','After','4','SampleTime','0');
    add_block('simulink/Math Operations/Sum',[mdl '/Mix'],'Position',[220 70 285 125],'Inputs','+--');
    add_block('simulink/Math Operations/Gain',[mdl '/Amplify'],'Position',[380 70 445 125],'Gain','2');
    add_block('simulink/Discontinuities/Saturation',[mdl '/Feedback'],'Position',[380 230 445 285],'LowerLimit','-1','UpperLimit','3');
    add_block('simulink/Sinks/Out1',[mdl '/Y1'],'Position',[840 75 905 130],'Port','1');
    add_block('simulink/Sinks/Out1',[mdl '/Y2'],'Position',[840 195 905 250],'Port','2');
    add_line(mdl,'Reference/1','Mix/1','autorouting','on');
    add_line(mdl,'Mix/1','Amplify/1','autorouting','on');
    add_line(mdl,'Amplify/1','Feedback/1','autorouting','on');
    add_line(mdl,'Feedback/1','Mix/2','autorouting','on');
    add_line(mdl,'Amplify/1','Y1/1','autorouting','on');
    add_line(mdl,'Mix/1','Y2/1','autorouting','on');
    add_block('simulink/Discontinuities/Saturation',[mdl '/Protection'],'Position',[570 325 665 385],'LowerLimit','-0.5','UpperLimit','1.25');
    add_line(mdl,'Amplify/1','Protection/1','autorouting','on');
    add_line(mdl,'Protection/1','Mix/3','autorouting','on');
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out=sim(mdl,'ReturnWorkspaceOutputs','on');
y=out.get('yout');
values=out.get('tout');
for i=1:2
    signal=y.getElement(i);
    assert(isequal(signal.Values.Time(:),values(:,1)));
    values(:,i+1)=double(signal.Values.Data(:));
end
assert(isequal(size(values),[65 3]) && all(isfinite(values),'all'));
save([mdl '.mat'],'values','-v7');
end
