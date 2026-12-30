function thermal069
% The same physical input drives an external junction source and an
% internal transfer between independent heat capacities. Only the former
% and the constant plate bias supply energy across the plant boundary.
if ~isfile('mfv_thermal068.slx'), thermal068; end
mdl = 'mfv_thermal069';
copyfile('mfv_thermal068.slx',[mdl '.slx'],'f');
load_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
base = 'fl_lib/Thermal/';
handle = @(name) get_param([mdl '/' name],'Handle');
step = add_block('simulink/Sources/Step',[mdl '/Thermal demand'], ...
    'Time','0.027525','Before','3000','After','-1700','SampleTime','0', ...
    'Position',[3500 1110 3590 1160]);
drive = add_block('nesl_utility/Simulink-PS Converter',[mdl '/Demand mW'], ...
    'Unit','mW','FilteringAndDerivatives','zero','Position',[3620 1110 3710 1160]);
ps = get_param(step,'PortHandles');
pc = get_param(drive,'PortHandles');
add_line(mdl,ps.Outport(1),pc.Inport(1),'autorouting','on');
zero = handle('Series zero');
left = [zero handle('Upper') zero];
right = [handle('Upper radiation') handle('Lower') handle('Plate')];
inlets = {singlePort(zero),'H',singlePort(zero)};
outlets = {'B','H','M'};
names = {'DriveW','TransferMW','BiasW'};
units = {'W','mW','W'};
for i=1:3
    y = 1050 + 140*i;
    location = [mdl '/Supply ' names{i}];
    if i<3
        src = add_block([base 'Thermal Sources/Controlled Heat Flow Rate Source'],location, ...
            'Position',[3760 y 3890 y+65]);
        simscape.addConnection(drive,singlePort(drive),src,'S');
    else
        src = add_block([base 'Thermal Sources/Heat Flow Rate Source'],location, ...
            'heat_flow','250','heat_flow_unit','mW','Position',[3760 y 3890 y+65]);
    end
    meter = add_block([base 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/Meter ' names{i}], ...
        'Position',[3950 y 4040 y+65]);
    simscape.addConnection(left(i),inlets{i},src,'A');
    simscape.addConnection(src,'B',meter,'A');
    simscape.addConnection(meter,'B',right(i),outlets{i});
    converter = add_block('nesl_utility/PS-Simulink Converter',[mdl '/Read ' names{i}], ...
        'Unit',units{i},'Position',[4110 y 4200 y+45]);
    simscape.addConnection(meter,'H',converter,singlePort(converter));
    output = add_block('simulink/Sinks/Out1',[mdl '/' names{i}], ...
        'Port',num2str(36+i),'Position',[4350 y 4400 y+30]);
    pc = get_param(converter,'PortHandles');
    po = get_param(output,'PortHandles');
    add_line(mdl,pc.Outport(1),po.Inport(1),'autorouting','on');
end
save_system(mdl);
out = sim(mdl,'ReturnWorkspaceOutputs','on');
THERMAL069 = [out.get('tout') out.get('yout')];
assert(isequal(size(THERMAL069),[10001 40]) && all(isfinite(THERMAL069),'all'));
v=(THERMAL069(:,34)+459.67)/1.8;
w=THERMAL069(:,36);
plate=THERMAL069(:,28);
drive=THERMAL069(:,38);
q=THERMAL069(:,37);
residual=q+drive-(w-v)/1.25-2e-9*(w.^4-plate.^4);
assert(max(abs(residual))<1e-5 && max(drive)>2.99 && min(drive)<-1.69);
assert(max(abs(drive-THERMAL069(:,39)/1000))<1e-8);
assert(max(abs(THERMAL069(:,40)-0.25))<1e-8);
save('thermal069.mat','THERMAL069','-v7');
end

function name=singlePort(block)
ports=simscape.connectionPortProperties(block);
assert(isscalar(ports));
name=ports.Name;
end
