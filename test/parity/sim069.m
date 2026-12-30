function sim069
% Recreate independent reference models in the standard Simulink libraries.
run_model('mfv_bus069');
run_model('mfv_loop069');
end

function run_model(mdl)
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','FixedStep','0.125','StopTime','8', ...
    'SaveTime','on','TimeSaveName','tout','SaveOutput','on','SaveFormat','Dataset', ...
    'OutputSaveName','yout','LimitDataPoints','off','Decimation','1');
if strcmp(mdl,'mfv_bus069')
    set_param(mdl,'Solver','FixedStepDiscrete');
    add_block('simulink/Sources/Step',[mdl '/Reference'],'Position',[40 65 105 120],'Time','1','Before','-2','After','4','SampleTime','0.125');
    add_block('simulink/Sources/Step',[mdl '/Other'],'Position',[40 160 105 215],'Time','2','Before','1','After','-3','SampleTime','0.125');
    add_block('simulink/Signal Routing/Mux',[mdl '/Samples'],'Position',[160 95 225 150],'Inputs','2');
    add_block('simulink/Sources/Constant',[mdl '/Offset'],'Position',[155 220 220 275],'Value','0.5');
    for source = {'Reference','Other','Offset'}
        set_param([mdl '/' source{1}],'OutDataTypeStr','double');
    end
    add_block('simulink/Signal Routing/Bus Creator',[mdl '/Bundle'],'Position',[240 130 265 185],'Inputs','2');
    add_block('simulink/Signal Routing/Bus Selector',[mdl '/Project'],'Position',[300 130 340 185], ...
        'OutputSignals','Offset,Samples','OutputAsBus','on');
    add_block('simulink/Signal Routing/Bus Selector',[mdl '/Read'],'Position',[375 130 440 185],'OutputSignals','Samples,Offset');
    add_block('simulink/Math Operations/Sum',[mdl '/Mix'],'Position',[500 130 565 185],'Inputs','+++');
    add_block('simulink/Discrete/Unit Delay',[mdl '/Hold'],'Position',[625 260 690 315],'InitialCondition','0.25','SampleTime','0.125');
    add_block('simulink/Math Operations/Gain',[mdl '/Decay'],'Position',[495 260 560 315],'Gain','0.5');
    add_block('simulink/Signal Routing/Demux',[mdl '/Split'],'Position',[660 130 725 185],'Outputs','2');
    add_block('simulink/Sinks/Out1',[mdl '/Y1'],'Position',[840 75 905 130],'Port','1');
    add_block('simulink/Sinks/Out1',[mdl '/Y2'],'Position',[840 195 905 250],'Port','2');
    add_line(mdl,'Reference/1','Samples/1','autorouting','on');
    add_line(mdl,'Other/1','Samples/2','autorouting','on');
    h=add_line(mdl,'Samples/1','Bundle/1','autorouting','on');
    set_param(h,'Name','Samples');
    h=add_line(mdl,'Offset/1','Bundle/2','autorouting','on');
    set_param(h,'Name','Offset');
    add_line(mdl,'Bundle/1','Project/1','autorouting','on');
    add_line(mdl,'Project/1','Read/1','autorouting','on');
    add_line(mdl,'Read/1','Mix/1','autorouting','on');
    add_line(mdl,'Read/2','Mix/2','autorouting','on');
    add_line(mdl,'Mix/1','Hold/1','autorouting','on');
    add_line(mdl,'Hold/1','Decay/1','autorouting','on');
    add_line(mdl,'Decay/1','Mix/3','autorouting','on');
    add_line(mdl,'Mix/1','Split/1','autorouting','on');
    add_line(mdl,'Split/1','Y1/1','autorouting','on');
    add_line(mdl,'Split/2','Y2/1','autorouting','on');
else
    set_param(mdl,'Solver','ode4','AlgebraicLoopMsg','warning');
    add_block('simulink/Sources/Step',[mdl '/Reference'],'Position',[40 65 105 120],'Time','1','Before','-2','After','4','SampleTime','0');
    add_block('simulink/Math Operations/Sum',[mdl '/Mix'],'Position',[220 70 285 125],'Inputs','+-');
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
end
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
