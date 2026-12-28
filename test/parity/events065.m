function events065
% All comparisons operate on the same sampled waveform, through zero
% and both interval boundaries. Keep the native data types until logging.
mdl='mfv_events065';
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.125','StopTime','8','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Dataset','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');
levels=[-2 -1 0 1 2 3 1 0 -2 -1 1 -3 0 2 -1 0 1];
add_block('simulink/Math Operations/Sum',[mdl '/Wave'],'Inputs','16', ...
    'IconShape','rectangular','Position',[250 20 300 1140]);
for k=1:16
    name=['Level' num2str(k)];
    before=0;
    after=levels(k+1)-levels(k);
    if k==1, before=levels(1); after=levels(2); end
    add_block('simulink/Sources/Step',[mdl '/' name],'Time',num2str(k/2), ...
        'Before',num2str(before),'After',num2str(after),'SampleTime','0.125', ...
        'Position',[50 70*k 120 70*k+35]);
    add_line(mdl,[name '/1'],['Wave/' num2str(k)],'autorouting','on');
end
base='simulink/Logic and Bit Operations/';
blocks={'Detect Change','Detect Increase','Detect Decrease','Detect Rise Positive', ...
    'Detect Rise Nonnegative','Detect Fall Negative','Detect Fall Nonpositive', ...
    'Compare To Zero','Interval Test','Interval Test Dynamic'};
paths=cellfun(@(x)[base x],blocks,'UniformOutput',false);
paths=[paths {'simulink/Discontinuities/Wrap To Zero', ...
    'simulink/Discontinuities/Coulomb & Viscous Friction','simulink/Math Operations/Polynomial'}];
args={{'vinit','-2'},{'vinit','-3'},{'vinit','0'},{'vinit','0'},{'vinit','0'}, ...
    {'vinit','1'},{'vinit','1'},{'relop','>='}, ...
    {'lowlimit','-1','uplimit','1','IntervalClosedLeft','off'}, ...
    {'IntervalClosedRight','off'},{'Threshold','2'},{'offset','0.5','gain','2'}, ...
    {'coefs','[2 -1 0 4]'}};
add_block('simulink/Sources/Step',[mdl '/Upper'],'Time','4','Before','2','After','1', ...
    'SampleTime','0.125','Position',[450 794 515 820]);
add_block('simulink/Sources/Constant',[mdl '/Lower'],'Value','-1','Position',[450 850 515 880]);
for k=1:numel(paths)
    name=['Test' num2str(k)];
    y=80*k;
    options=args{k};
    add_block(paths{k},[mdl '/' name],options{:},'Position',[620 y 755 y+50]);
    add_block('simulink/Sinks/Out1',[mdl '/Y' num2str(k)],'Port',num2str(k),...
        'Position',[900 y 970 y+35]);
    if k==10
        add_line(mdl,'Upper/1',[name '/1'],'autorouting','on');
        add_line(mdl,'Wave/1',[name '/2'],'autorouting','on');
        add_line(mdl,'Lower/1',[name '/3'],'autorouting','on');
    else
        add_line(mdl,'Wave/1',[name '/1'],'autorouting','on');
    end
    add_line(mdl,[name '/1'],['Y' num2str(k) '/1'],'autorouting','on');
end
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out=sim(mdl,'ReturnWorkspaceOutputs','on');
y=out.get('yout');
EVENTS065=out.get('tout');
for k=1:numel(paths)
    signal=y.getElement(k);
    assert(isequal(signal.Values.Time(:),EVENTS065(:,1)));
    EVENTS065(:,k+1)=double(signal.Values.Data(:));
end
assert(isequal(size(EVENTS065),[65 14]) && all(isfinite(EVENTS065),'all'));
assert(sum(EVENTS065(:,2))==16 && sum(EVENTS065(:,5))==4);
save('events065.mat','EVENTS065','-v7');
end
