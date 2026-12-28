function joule065
% Rerun the complete bridge AND a separate pair of series heaters. They
% share a Simulink step, not an electrical node, thermal mass or solver.
if ~isfile('mfv_joule064.slx')
    joule064;
end
mdl = 'mfv_joule065';
copyfile('mfv_joule064.slx',[mdl '.slx'],'f');
load_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
electrical = 'fl_lib/Electrical/';
thermal = 'fl_lib/Thermal/';
input = add_block('nesl_utility/Simulink-PS Converter',[mdl '/Series input'], ...
    'Unit','V','FilteringAndDerivatives','zero');
supply = add_block([electrical 'Electrical Sources/Controlled Voltage Source'],[mdl '/Series supply']);
current = add_block([electrical 'Electrical Sensors/Current Sensor'],[mdl '/Series ammeter']);
a = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Upper']);
b = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Lower']);
ground = add_block([electrical 'Electrical Elements/Electrical Reference'],[mdl '/Series ground']);
config = add_block('nesl_utility/Solver Configuration',[mdl '/Series solver']);
resistance = [thermal 'Thermal Elements/Thermal Resistance'];
pa = add_block(resistance,[mdl '/Upper contact'],'resistance','1');
pb = add_block(resistance,[mdl '/Lower contact'],'resistance','2');
plate = add_block([thermal 'Thermal Elements/Thermal Mass'],[mdl '/Plate'], ...
    'mass','0.01','sp_heat','2','T','300','T_specify','on','T_priority','High');
flux = add_block([thermal 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/Plate flow']);
wall = add_block(resistance,[mdl '/Plate wall'],'resistance','4');
air = add_block([thermal 'Thermal Sources/Temperature Source'],[mdl '/Series air']);
zero = add_block([thermal 'Thermal Elements/Thermal Reference'],[mdl '/Series zero']);
ts = [thermal 'Thermal Sensors/Temperature Sensor'];
ta = add_block(ts,[mdl '/Upper temp']);
tb = add_block(ts,[mdl '/Lower temp']);
tp = add_block(ts,[mdl '/Plate temp']);
va = add_block([electrical 'Electrical Sensors/Voltage Sensor'],[mdl '/Upper volts']);
vb = add_block([electrical 'Electrical Sensors/Voltage Sensor'],[mdl '/Lower volts']);
handles = [input supply current a b ground config pa pb plate flux wall air zero ta tb tp va vb];
for k = 1:numel(handles)
    x = 2450 + 175*mod(k-1,5);
    y = 110 + 160*floor((k-1)/5);
    set_param(handles(k),'Position',[x y x+85 y+65]);
end
add_line(mdl,'Voltage step/1','Series input/1','autorouting','on');
simscape.addConnection(input,singlePort(input),supply,'vT');
simscape.addConnection(supply,'p',current,'p');
simscape.addConnection(current,'n',a,'p');
simscape.addConnection(a,'n',b,'p');
simscape.addConnection(b,'n',supply,'n');
simscape.addConnection(supply,'n',ground,singlePort(ground));
simscape.addConnection(supply,'n',config,singlePort(config));
simscape.addConnection(a,'H',pa,'A');
simscape.addConnection(b,'H',pb,'A');
simscape.addConnection(pa,'B',plate,'M');
simscape.addConnection(pb,'B',plate,'M');
simscape.addConnection(plate,'M',flux,'A');
simscape.addConnection(flux,'B',wall,'A');
simscape.addConnection(wall,'B',air,singlePort(air));
simscape.addConnection(a,'H',ta,'A');
simscape.addConnection(b,'H',tb,'A');
simscape.addConnection(plate,'M',tp,'A');
for sensor = [ta tb tp]
    simscape.addConnection(sensor,'B',zero,singlePort(zero));
end
simscape.addConnection(a,'p',va,'p');
simscape.addConnection(a,'n',va,'n');
simscape.addConnection(b,'p',vb,'p');
simscape.addConnection(b,'n',vb,'n');
sensors = [ta tb tp current va vb flux];
ports = {'T','T','T','I','V','V','H'};
units = {'K','K','K','A','V','mV','mW'};
names = {'UpperK','LowerK','PlateK','SeriesA','UpperV','LowerMV','EscapeMW'};
for k = 1:numel(sensors)
    y = 690 + 90*k;
    converter = add_block('nesl_utility/PS-Simulink Converter', ...
        [mdl '/Read' names{k}],'Unit',units{k},'Position',[3000 y 3090 y+45]);
    output = add_block('simulink/Sinks/Out1',[mdl '/' names{k}], ...
        'Port',num2str(24+k),'Position',[3250 y 3300 y+30]);
    simscape.addConnection(sensors(k),ports{k},converter,singlePort(converter));
    pc = get_param(converter,'PortHandles');
    po = get_param(output,'PortHandles');
    add_line(mdl,pc.Outport(1),po.Inport(1),'autorouting','on');
end
save_system(mdl);
out = sim(mdl,'ReturnWorkspaceOutputs','on');
DUAL065 = [out.get('tout') out.get('yout')];
assert(isequal(size(DUAL065),[10001 32]) && all(isfinite(DUAL065),'all'));
assert(max(abs(DUAL065(:,1)-(0:10000)'*5e-6)) < 1e-12);
assert(max(abs(DUAL065(1,26:28)-300)) < 1e-6);
assert(max(abs(DUAL065(:,30)+DUAL065(:,31)*1e-3-DUAL065(:,10)-DUAL065(:,17)*1e-3)) < 1e-6);
assert(max(abs(DUAL065(:,32)*1e-3-(DUAL065(:,28)-293.15)/4)) < 1e-6);
assert(DUAL065(end,29)>3.9 && DUAL065(end,27)>DUAL065(end,26));
save('joule065.mat','DUAL065','-v7');
end

function name = singlePort(block)
ports = simscape.connectionPortProperties(block);
assert(isscalar(ports),'Expected exactly one physical port on %s',getfullname(block));
name = ports.Name;
end
