function sim066
% Recreate both reference models with standard libraries, in the current folder.
vectors066;
network066;
end

function vectors066
mdl='mfv_sim066';
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','FixedStepDiscrete', ...
    'FixedStep','0.125','StopTime','4','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Dataset','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');
add_block('simulink/Signal Routing/Mux',[mdl '/Wave'],'Inputs','4','Position',[200 20 215 420]);
initial=[-2 1 0 4];
final=[3 -1 2 1];
for i=1:4
    name=['U' num2str(i)];
    add_block('simulink/Sources/Step',[mdl '/' name],'Time',num2str(i/2), ...
        'Before',num2str(initial(i)),'After',num2str(final(i)), ...
        'SampleTime','0.125','Position',[40 90*i 120 90*i+45]);
    add_line(mdl,[name '/1'],['Wave/' num2str(i)],'autorouting','on');
end
math='simulink/Math Operations/';
add_block([math 'Gain'],[mdl '/Scale'],'Gain','2','Position',[245 175 320 225]);
add_block([math 'Bias'],[mdl '/Offset'],'Bias','-1','Position',[360 175 430 225]);
add_block('simulink/Discrete/Unit Delay',[mdl '/Hold'],'SampleTime','0.125',...
    'InitialCondition','0','Position',[490 20 550 60]);
add_block('simulink/Sources/Constant',[mdl '/Weights'],'Value','[2 -1 3 -2]', ...
    'Position',[490 85 600 125]);
add_block([math 'Dot Product'],[mdl '/Projection'],'Position',[670 25 750 90]);
add_block([math 'Sum'],[mdl '/Total'],'Inputs','+','Position',[670 130 750 170]);
add_block([math 'Product'],[mdl '/Joint'],'Inputs','1','Position',[670 200 750 240]);
add_block([math 'MinMax'],[mdl '/Largest'],'Inputs','1','Function','max','Position',[670 270 750 310]);
add_block('simulink/Signal Routing/Demux',[mdl '/Groups'],'Outputs','[2 2]',...
    'Position',[520 320 540 475]);
add_block([math 'Sum'],[mdl '/First'],'Inputs','+','Position',[670 340 750 380]);
add_block([math 'Sum'],[mdl '/Last'],'Inputs','+','Position',[670 410 750 450]);
add_block('simulink/Logic and Bit Operations/Detect Change',[mdl '/Changes'],'vinit','0', ...
    'Position',[490 520 580 575]);
add_block('simulink/Signal Routing/Demux',[mdl '/Flags'],'Outputs','4','Position',[680 480 700 770]);
pairs={'Wave/1','Scale/1';'Scale/1','Offset/1';'Offset/1','Hold/1';'Hold/1','Projection/1';...
    'Weights/1','Projection/2';'Offset/1','Total/1';'Offset/1','Joint/1';'Offset/1','Largest/1'; ...
    'Offset/1','Groups/1';'Groups/1','First/1';'Groups/2','Last/1';'Offset/1','Changes/1'; ...
    'Changes/1','Flags/1'};
for i=1:size(pairs,1)
    add_line(mdl,pairs{i,1},pairs{i,2},'autorouting','on');
end
outputs={'Projection/1','Total/1','Joint/1','Largest/1','First/1','Last/1', ...
    'Flags/1','Flags/2','Flags/3','Flags/4'};
for i=1:10
    name=['Y' num2str(i)];
    add_block('simulink/Sinks/Out1',[mdl '/' name],'Port',num2str(i),'Position',[890 i*70 950 i*70+25]);
    add_line(mdl,outputs{i},[name '/1'],'autorouting','on');
end
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out=sim(mdl,'ReturnWorkspaceOutputs','on');
y=out.get('yout');
VECTORS066=out.get('tout');
for i=1:10
    signal=y.getElement(i);
    assert(isequal(signal.Values.Time(:),VECTORS066(:,1)));
    VECTORS066(:,i+1)=double(signal.Values.Data(:));
end
assert(isequal(size(VECTORS066),[33 11]) && all(isfinite(VECTORS066),'all'));
assert(all(VECTORS066(:,3)==VECTORS066(:,6)+VECTORS066(:,7)));
save('sim066.mat','VECTORS066','-v7');
end

function network066
if ~isfile('mfv_joule065.slx'), joule065; end
mdl='mfv_thermal_sim066';
copyfile('mfv_joule065.slx',[mdl '.slx'],'f');
load_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
base='fl_lib/Thermal/';
r=[1 2 1 2 4];
contacts=zeros(1,5);
for k=1:5
    contacts(k)=add_block([base 'Thermal Elements/Thermal Resistance'], ...
        [mdl '/Contact' num2str(k)],'resistance',num2str(r(k)), ...
        'Position',[3500 100*k 3590 100*k+50]);
end
handle=@(name) get_param([mdl '/' name],'Handle');
simscape.addConnection(handle('Upper'),'H',contacts(1),'A');
simscape.addConnection(contacts(1),'B',contacts(2),'A');
simscape.addConnection(contacts(2),'B',contacts(3),'A');
simscape.addConnection(contacts(3),'B',handle('Lower'),'H');
simscape.addConnection(contacts(4),'A',contacts(1),'B');
simscape.addConnection(contacts(5),'A',contacts(2),'B');
simscape.addConnection(contacts(4),'B',handle('Plate'),'M');
simscape.addConnection(contacts(5),'B',handle('Plate'),'M');
names={'JunctionC','JunctionF','SpreadMK'};
units={'degC','degF','mK'};
for k=1:3
    sensor=add_block([base 'Thermal Sensors/Temperature Sensor'], ...
        [mdl '/Sensor' names{k}],'Position',[3740 130*k 3810 130*k+50]);
    converter=add_block('nesl_utility/PS-Simulink Converter',[mdl '/Read' names{k}], ...
        'Unit',units{k},'Position',[3910 130*k 4000 130*k+50]);
    if k<3
        set_param(converter,'AffineConversion','on');
        simscape.addConnection(sensor,'A',contacts(k),'B');
        zero=handle('Series zero');
        simscape.addConnection(sensor,'B',zero,singlePort(zero));
    else
        simscape.addConnection(sensor,'A',contacts(1),'B');
        simscape.addConnection(sensor,'B',contacts(2),'B');
    end
    simscape.addConnection(sensor,'T',converter,singlePort(converter));
    output=add_block('simulink/Sinks/Out1',[mdl '/' names{k}],'Port',num2str(k+31), ...
        'Position',[4100 130*k 4160 130*k+30]);
    pc=get_param(converter,'PortHandles');
    po=get_param(output,'PortHandles');
    add_line(mdl,pc.Outport(1),po.Inport(1),'autorouting','on');
end
save_system(mdl);
out=sim(mdl,'ReturnWorkspaceOutputs','on');
THERMAL066=[out.get('tout') out.get('yout')];
assert(isequal(size(THERMAL066),[10001 35]) && all(isfinite(THERMAL066),'all'));
j1=THERMAL066(:,33)+273.15;
j2=(THERMAL066(:,34)+459.67)/1.8;
assert(max(abs(j1-j2-1e-3*THERMAL066(:,35)))<1e-6);
assert(max(abs(THERMAL066(:,26)-j1+(j2-j1)/2+(THERMAL066(:,28)-j1)/2))<1e-5);
save('thermal_sim066.mat','THERMAL066','-v7');
end

function name=singlePort(block)
ports=simscape.connectionPortProperties(block);
assert(isscalar(ports));
name=ports.Name;
end
