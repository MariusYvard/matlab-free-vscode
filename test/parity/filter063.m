function filter063
% Two DSP System Toolbox realizations sampled on independent clocks.
mdl = 'mfv_filter063';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.01','StopTime','2','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Dataset','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');
periods = [2 5];
for k = 1:2
    tick = num2str(periods(k)/100);
    row = 280*(k-1);
    if k==1
        name = 'Transposed';
        step = {'Time','0.24','Before','-0.5','After','1.75'};
        reset = '0.42';
        structure = 'Direct form II transposed';
        params = {'Numerator','[0.5 0.25]','Denominator','[1 -0.5 0.125]', ...
                  'InitialStates','[1 -2]'};
    else
        name = 'Separate';
        step = {'Time','0.5','Before','0.5','After','-1'};
        reset = '1.2';
        structure = 'Direct form I';
        params = {'Numerator','[0.25 0.5 0.125]','Denominator','[1 -0.25]', ...
                  'InitialStates','[0.125 -0.25]','InitialDenominatorStates','0.5'};
    end
    add_block('simulink/Sources/Step',[mdl '/Input' name],step{:}, ...
        'SampleTime',tick,'Position',[50 row+40 170 row+90]);
    add_block('simulink/Sources/Step',[mdl '/Restart' name], ...
        'Time',reset,'Before','0','After','1','SampleTime',tick, ...
        'Position',[50 row+150 170 row+200]);
    block = add_block('simulink/Discrete/Discrete Filter',[mdl '/Filter' name], ...
        'SampleTime',tick,'Position',[300 row+60 500 row+180]);
    set_param(block,'FilterStructure',structure);
    set_param(block,params{:},'ExternalReset','Rising');
    add_block('simulink/Sinks/Out1',[mdl '/' name], ...
        'Port',num2str(k),'Position',[610 row+90 700 row+140]);
    add_line(mdl,['Input' name '/1'],['Filter' name '/1'],'autorouting','on');
    add_line(mdl,['Restart' name '/1'],['Filter' name '/2'],'autorouting','on');
    add_line(mdl,['Filter' name '/1'],[name '/1'],'autorouting','on');
end
file = fullfile(pwd,[mdl '.slx']);
save_system(mdl,file);
close_system(mdl,0);
load_system(file);
out = sim(mdl,'ReturnWorkspaceOutputs','on');
measurements = out.get('yout');
% Keep native hits in the SLX and hold each recorded value on the 10 ms
% observation grid. Rounding avoids a one-hit shift at binary fractions.
grid = (0:200)';
FILTER063 = [grid/100 zeros(201,2)];
for k=1:2
    signal = measurements.getElement(k);
    times = signal.Values.Time(:);
    values = double(signal.Values.Data(:));
    hits = round(times*100);
    assert(max(abs(times-hits/100)) < 1e-12 && all(diff(hits)>0));
    assert(all(ismember((0:periods(k):200)',hits)));
    FILTER063(:,k+1) = interp1(hits,values,grid,'previous');
end
assert(all(isfinite(FILTER063),'all'));
assert(abs(FILTER063(43,2)-1.875)<1e-12);
assert(abs(FILTER063(121,3)+0.09375)<1e-12);
save('filter063.mat','FILTER063','-v7');
end
