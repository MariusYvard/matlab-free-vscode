function joule063(stacked,alternating)
if nargin<1, stacked=false; end
if nargin<2, alternating=false; end
% Build and run the reference directly from Simscape Foundation components.
% No MATLAB Free model, solver, temperature law or energy output is loaded.
mdl = 'mfv_joule063';
if stacked, mdl='mfv_joule070'; end
if alternating, mdl='mfv_joule071'; end
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode14x','FixedStep','5e-6', ...
    'StopTime','0.05','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');

electrical = 'fl_lib/Electrical/';
thermal = 'fl_lib/Thermal/';
if alternating
    step = add_block('simulink/Sources/Sine Wave',[mdl '/Excitation'], ...
        'Frequency','80','Bias','2','Amplitude','1','Phase','0', ...
        'SampleTime','0','Position',[40 720 120 760]);
else
    step = add_block('simulink/Sources/Step',[mdl '/Voltage step'],'Time','0.012525', ...
        'Before','2','After','8','SampleTime','5e-6','Position',[40 720 120 760]);
end
input = add_block('nesl_utility/Simulink-PS Converter',[mdl '/Command'], ...
    'Unit','V','FilteringAndDerivatives','zero','Position',[220 720 310 760]);
supply = add_block([electrical 'Electrical Sources/Controlled Voltage Source'],[mdl '/Voltage']);
current = add_block([electrical 'Electrical Sensors/Current Sensor'],[mdl '/Ammeter']);
ground = add_block([electrical 'Electrical Elements/Electrical Reference'],[mdl '/Ground']);
config = add_block('nesl_utility/Solver Configuration',[mdl '/Solver']);
% Foundation defaults for Thermal Resistor (R2025b): R0=1 Ohm, T0=298.15 K,
% alpha=5e-5/K, tc=10 s, K_d=0.001 W/K and T initial target=300 K.
heater = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Heater']);
flux = add_block([thermal 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/HeatFlow']);
% Thermal Resistance defaults to 1 K/W. Temperature Source defaults to 293.15 K.
resistance = [thermal 'Thermal Elements/Thermal Resistance'];
wall = add_block(resistance,[mdl '/Wall'],'resistance','4');
air = add_block([thermal 'Thermal Sources/Temperature Source'],[mdl '/Air']);
probe = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Thermometer']);
zero = add_block([thermal 'Thermal Elements/Thermal Reference'],[mdl '/Zero']);
contact = add_block([thermal 'Thermal Elements/Thermal Resistance'],[mdl '/Contact']);
housing = add_block([thermal 'Thermal Elements/Thermal Mass'],[mdl '/Housing'], ...
    'mass','0.01','sp_heat','2','T','300','T_specify','on','T_priority','High');
probe2 = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Case sensor']);
sink = add_block([thermal 'Thermal Elements/Thermal Mass'],[mdl '/Fins'], ...
    'mass','0.01','sp_heat','3','T','300','T_specify','on','T_priority','High');
parallel = add_block(resistance,[mdl '/Parallel path'],'resistance','4');
bypass = add_block(resistance,[mdl '/Bypass'],'resistance','2');
bridge = add_block(resistance,[mdl '/Bridge'],'resistance','3');
sinkWall = add_block(resistance,[mdl '/Sink wall'],'resistance','2');
probe3 = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Sink sensor']);
probe4 = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Gradient']);
sinkFlux = add_block([thermal 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/Fin flow']);
crossFlux = add_block([thermal 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/Bridge flow']);
meter = add_block([electrical 'Electrical Sensors/Voltage Sensor'],[mdl '/Voltmeter']);
branch = add_block([thermal 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/Branch flow']);
step2 = add_block('simulink/Sources/Step',[mdl '/Second step'],'Time','0.031025', ...
    'Before','6000','After','3000','SampleTime','5e-6','Position',[40 840 120 880]);
input2 = add_block('nesl_utility/Simulink-PS Converter',[mdl '/Command B'], ...
    'Unit','mV','FilteringAndDerivatives','zero','Position',[220 840 310 880]);
supply2 = add_block([electrical 'Electrical Sources/Controlled Voltage Source'],[mdl '/Voltage B']);
heater2 = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Load B']);
heater3 = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Common load']);
toCase = add_block(resistance,[mdl '/B to case'],'resistance','2');
toSink = add_block(resistance,[mdl '/B to fins'],'resistance','1');
returnSink = add_block(resistance,[mdl '/Common to fins'],'resistance','1');
returnB = add_block(resistance,[mdl '/Common to B'],'resistance','4');
sensor2 = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/B temp']);
sensor3 = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Common temp']);
amp2 = add_block([electrical 'Electrical Sensors/Current Sensor'],[mdl '/B current']);
amp3 = add_block([electrical 'Electrical Sensors/Current Sensor'],[mdl '/Common current']);
volt2 = add_block([electrical 'Electrical Sensors/Voltage Sensor'],[mdl '/B voltage']);
volt3 = add_block([electrical 'Electrical Sensors/Voltage Sensor'],[mdl '/Common voltage']);
handles = [supply current heater contact flux wall ground config probe zero housing air probe2 ...
    sink parallel bypass bridge sinkWall probe3 probe4 sinkFlux crossFlux meter branch ...
    supply2 heater2 heater3 toCase toSink returnSink returnB sensor2 sensor3 amp2 amp3 volt2 volt3];
for k = 1:numel(handles)
    x = 70 + 180*mod(k-1,10);
    y = 90 + 150*floor((k-1)/10);
    set_param(handles(k),'Position',[x y x+85 y+65]);
end
ps = get_param(step,'PortHandles');
pc = get_param(input,'PortHandles');
add_line(mdl,ps.Outport(1),pc.Inport(1),'autorouting','on');
simscape.addConnection(input,singlePort(input),supply,'vT');
simscape.addConnection(supply,'p',current,'p');
simscape.addConnection(current,'n',heater,'p');
% The return current runs through a third resistor. Neither source
% directly fixes the potential of the junction between the three loads.
ps = get_param(step2,'PortHandles');
pc = get_param(input2,'PortHandles');
add_line(mdl,ps.Outport(1),pc.Inport(1),'autorouting','on');
simscape.addConnection(input2,singlePort(input2),supply2,'vT');
if stacked
    simscape.addConnection(supply2,'n',supply,'p');
else
    simscape.addConnection(supply2,'n',supply,'n');
end
simscape.addConnection(supply2,'p',amp2,'p');
simscape.addConnection(amp2,'n',heater2,'p');
simscape.addConnection(heater,'n',heater2,'n');
simscape.addConnection(heater,'n',amp3,'p');
simscape.addConnection(amp3,'n',heater3,'p');
simscape.addConnection(heater3,'n',supply,'n');
simscape.addConnection(heater2,'p',volt2,'p');
simscape.addConnection(heater2,'n',volt2,'n');
simscape.addConnection(heater3,'p',volt3,'p');
simscape.addConnection(heater3,'n',volt3,'n');
simscape.addConnection(supply,'n',ground,singlePort(ground));
simscape.addConnection(supply,'n',config,singlePort(config));
simscape.addConnection(heater,'H',contact,'A');
simscape.addConnection(contact,'B',housing,'M');
simscape.addConnection(housing,'M',flux,'A');
simscape.addConnection(housing,'M',probe2,'A');
simscape.addConnection(probe2,'B',zero,singlePort(zero));
simscape.addConnection(flux,'B',wall,'A');
simscape.addConnection(wall,'B',air,singlePort(air));
simscape.addConnection(heater,'H',probe,'A');
simscape.addConnection(probe,'B',zero,singlePort(zero));

% Parallel body-to-case paths and a bridge sensed from sink to case.
simscape.addConnection(heater,'p',meter,'p');
simscape.addConnection(heater,'n',meter,'n');
simscape.addConnection(heater,'H',branch,'A');
simscape.addConnection(branch,'B',parallel,'A');
simscape.addConnection(parallel,'B',housing,'M');
simscape.addConnection(heater,'H',bypass,'A');
simscape.addConnection(bypass,'B',sink,'M');
simscape.addConnection(housing,'M',bridge,'A');
simscape.addConnection(bridge,'B',crossFlux,'B');
simscape.addConnection(sink,'M',crossFlux,'A');
simscape.addConnection(sink,'M',sinkFlux,'A');
simscape.addConnection(sinkFlux,'B',sinkWall,'A');
simscape.addConnection(sinkWall,'B',air,singlePort(air));
simscape.addConnection(sink,'M',probe3,'A');
simscape.addConnection(probe3,'B',zero,singlePort(zero));
simscape.addConnection(heater,'H',probe4,'A');
simscape.addConnection(probe4,'B',sink,'M');

simscape.addConnection(heater2,'H',toCase,'A');
simscape.addConnection(toCase,'B',housing,'M');
simscape.addConnection(heater2,'H',toSink,'A');
simscape.addConnection(toSink,'B',sink,'M');
simscape.addConnection(heater3,'H',returnSink,'A');
simscape.addConnection(returnSink,'B',sink,'M');
simscape.addConnection(heater3,'H',returnB,'A');
simscape.addConnection(returnB,'B',heater2,'H');
simscape.addConnection(heater2,'H',sensor2,'A');
simscape.addConnection(sensor2,'B',zero,singlePort(zero));
simscape.addConnection(heater3,'H',sensor3,'A');
simscape.addConnection(sensor3,'B',zero,singlePort(zero));

sensors = [probe current flux probe2 probe3 sinkFlux crossFlux probe4 meter branch sensor2 sensor3 amp2 amp3 volt2 volt3];
ports = {'T','I','H','T','T','H','H','T','V','H','T','T','I','I','V','V'};
units = {'K','A','W','K','K','W','W','K','V','W','K','K','mA','A','V','mV'};
names = {'Temperature','Current','Loss','Case','Sink','SinkLoss','Between','Difference','AppliedVoltage','Branch', ...
    'Temp2','Temp3','Current2','Current3','Voltage2','Voltage3'};
for k = 1:numel(sensors)
    y = 600 + 90*k;
    converter = add_block('nesl_utility/PS-Simulink Converter', ...
        [mdl '/Read' names{k}],'Unit',units{k},'Position',[710 y 800 y+45]);
    output = add_block('simulink/Sinks/Out1',[mdl '/' names{k}], ...
        'Port',num2str(k),'Position',[930 y 985 y+30]);
    simscape.addConnection(sensors(k),ports{k},converter,singlePort(converter));
    pc = get_param(converter,'PortHandles');
    po = get_param(output,'PortHandles');
    add_line(mdl,pc.Outport(1),po.Inport(1),'autorouting','on');
end
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out = sim(mdl,'ReturnWorkspaceOutputs','on');
MESH063 = [out.get('tout') out.get('yout')];
assert(isequal(size(MESH063),[10001 17]) && all(isfinite(MESH063),'all'));
assert(max(abs(MESH063(:,1)-(0:10000)'*5e-6)) < 1e-12);
assert(max(abs(MESH063(1,[2 5 6 12 13])-300))<1e-6 && MESH063(1,3)<0);
if ~stacked, assert(MESH063(end,3)>4 && MESH063(end,2)>MESH063(end,5)); end
assert(max(abs(MESH063(:,9)-(MESH063(:,2)-MESH063(:,6))))<1e-6);
assert(max(abs(MESH063(:,8)-(MESH063(:,6)-MESH063(:,5))/3))<1e-6);
assert(max(abs(MESH063(:,11)-(MESH063(:,2)-MESH063(:,5))/4))<1e-6);
assert(max(abs(MESH063(:,3)+MESH063(:,14)*1e-3-MESH063(:,15)))<1e-6);
if ~stacked, assert(MESH063(1,14)>0 && MESH063(end,14)<0); end
v1 = MESH063(:,10)+MESH063(:,17)*1e-3;
v2 = MESH063(:,16)+MESH063(:,17)*1e-3;
if alternating
    assert(max(abs(v1-2-sin(80*MESH063(:,1))))<1e-6);
else
    assert(abs(v1(1)-2)<1e-6 && abs(v1(end)-8)<1e-6);
end
if stacked, v2=v2-v1; end
assert(abs(v2(1)-6)<1e-6 && abs(v2(end)-3)<1e-6);
if alternating
    MESH071=MESH063;
    save('joule071.mat','MESH071','-v7');
elseif stacked
    MESH070=MESH063;
    save('joule070.mat','MESH070','-v7');
else
    save('joule063.mat','MESH063','-v7');
end
end

function name = singlePort(block)
ports = simscape.connectionPortProperties(block);
assert(isscalar(ports),'Expected exactly one physical port on %s',getfullname(block));
name = ports.Name;
end
