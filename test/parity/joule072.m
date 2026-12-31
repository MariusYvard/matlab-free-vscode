function joule072
% Build and run the reference directly from Simscape Foundation components.
% No MATLAB Free model, solver, temperature law or energy output is loaded.
HOT072 = buildNetwork('mfv_joule072','8');
COLD072 = buildNetwork('mfv_joule072_cold','2');
assert(HOT072(end,2)>309 && COLD072(end,2)<298);
assert(max(abs(HOT072(:,4)-(HOT072(:,2)-293.15)))<1e-6);
save('joule072.mat','HOT072','COLD072','-v7');
end

function data = buildNetwork(mdl,voltage)
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode14x','FixedStep','5e-6', ...
    'StopTime','0.05','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');

electrical = 'fl_lib/Electrical/';
thermal = 'fl_lib/Thermal/';
supply = add_block([electrical 'Electrical Sources/DC Voltage Source'],[mdl '/Supply'],'v0',voltage);
current = add_block([electrical 'Electrical Sensors/Current Sensor'],[mdl '/Ammeter']);
ground = add_block([electrical 'Electrical Elements/Electrical Reference'],[mdl '/Ground']);
config = add_block('nesl_utility/Solver Configuration',[mdl '/Solver']);
% Foundation defaults for Thermal Resistor (R2025b): R0=1 Ohm, T0=298.15 K,
% alpha=5e-5/K, tc=10 s, K_d=0.001 W/K and T initial target=300 K.
heater = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Heater']);
second = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Second'],'R0','2');
plate = add_block([thermal 'Thermal Elements/Thermal Mass'],[mdl '/Plate'], ...
    'mass','0.01','sp_heat','2','T','300','T_specify','on','T_priority','High');
flux = add_block([thermal 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/HeatFlow']);
% Thermal Resistance defaults to 1 K/W. Temperature Source defaults to 293.15 K.
wall = add_block([thermal 'Thermal Elements/Thermal Resistance'],[mdl '/Wall']);
air = add_block([thermal 'Thermal Sources/Temperature Source'],[mdl '/Air']);
probe = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Thermometer']);
zero = add_block([thermal 'Thermal Elements/Thermal Reference'],[mdl '/Zero']);
handles = [supply current heater flux wall air ground config probe zero second plate];
for k = 1:numel(handles)
    x = 70 + 180*mod(k-1,6);
    y = 90 + 150*floor((k-1)/6);
    set_param(handles(k),'Position',[x y x+85 y+65]);
end
simscape.addConnection(supply,'p',current,'p');
simscape.addConnection(current,'n',heater,'p');
simscape.addConnection(heater,'n',second,'p');
simscape.addConnection(supply,'n',second,'n');
simscape.addConnection(heater,'H',second,'H');
simscape.addConnection(heater,'H',plate,'M');
simscape.addConnection(supply,'n',ground,singlePort(ground));
simscape.addConnection(supply,'n',config,singlePort(config));
simscape.addConnection(heater,'H',flux,'A');
simscape.addConnection(flux,'B',wall,'A');
simscape.addConnection(wall,'B',air,singlePort(air));
simscape.addConnection(heater,'H',probe,'A');
simscape.addConnection(probe,'B',zero,singlePort(zero));

% Keep all three sensors independent of the model under test.
sensors = [probe current flux];
ports = {'T','I','H'};
units = {'K','A','W'};
names = {'Temperature','Current','Loss'};
for k = 1:3
    y = 360 + 90*k;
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
data=measureSensors(mdl);
end

function name = singlePort(block)
ports = simscape.connectionPortProperties(block);
assert(isscalar(ports),'Expected exactly one physical port on %s',getfullname(block));
name = ports.Name;
end

function data = measureSensors(mdl)
out = sim(mdl,'ReturnWorkspaceOutputs','on');
data = [out.get('tout') out.get('yout')];
assert(isequal(size(data),[10001 4]) && all(isfinite(data),'all'));
assert(max(abs(data(:,1)-(0:10000)'*5e-6)) < 1e-12);
assert(abs(data(1,2)-300)<1e-6 && all(data(:,3)>0));
assert(abs(data(1,4)-6.85)<1e-6 && all(data(:,4)>0));
fprintf('Simscape %s, final T=%.9g K, I=%.9g A, Q=%.9g W\n',mdl,data(end,2:4));
end
