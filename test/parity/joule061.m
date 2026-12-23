function joule061
% Build and run the reference directly from Simscape Foundation components.
% No MATLAB Free model, solver, temperature law or energy output is loaded.
mdl = 'mfv_joule061';
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode14x','FixedStep','5e-6', ...
    'StopTime','0.05','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');

electrical = 'fl_lib/Electrical/';
thermal = 'fl_lib/Thermal/';
step = add_block('simulink/Sources/Step',[mdl '/Voltage step'],'Time','0.012525', ...
    'Before','2','After','8','SampleTime','5e-6','Position',[40 540 120 580]);
input = add_block('nesl_utility/Simulink-PS Converter',[mdl '/Command'], ...
    'Unit','V','FilteringAndDerivatives','zero','Position',[220 540 310 580]);
supply = add_block([electrical 'Electrical Sources/Controlled Voltage Source'],[mdl '/Voltage']);
current = add_block([electrical 'Electrical Sensors/Current Sensor'],[mdl '/Ammeter']);
ground = add_block([electrical 'Electrical Elements/Electrical Reference'],[mdl '/Ground']);
config = add_block('nesl_utility/Solver Configuration',[mdl '/Solver']);
% Foundation defaults for Thermal Resistor (R2025b): R0=1 Ohm, T0=298.15 K,
% alpha=5e-5/K, tc=10 s, K_d=0.001 W/K and T initial target=300 K.
heater = add_block([electrical 'Electrical Elements/Thermal Resistor'],[mdl '/Heater']);
flux = add_block([thermal 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/HeatFlow']);
% Thermal Resistance defaults to 1 K/W. Temperature Source defaults to 293.15 K.
wall = add_block([thermal 'Thermal Elements/Thermal Resistance'],[mdl '/Wall']);
air = add_block([thermal 'Thermal Sources/Temperature Source'],[mdl '/Air']);
probe = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Thermometer']);
zero = add_block([thermal 'Thermal Elements/Thermal Reference'],[mdl '/Zero']);
contact = add_block([thermal 'Thermal Elements/Thermal Resistance'],[mdl '/Contact']);
housing = add_block([thermal 'Thermal Elements/Thermal Mass'],[mdl '/Housing'], ...
    'mass','0.01','sp_heat','2','T','300','T_specify','on','T_priority','High');
probe2 = add_block([thermal 'Thermal Sensors/Temperature Sensor'],[mdl '/Case sensor']);
handles = [supply current heater contact flux wall ground config probe zero housing air probe2];
for k = 1:numel(handles)
    x = 70 + 180*mod(k-1,6);
    y = 90 + 150*floor((k-1)/6);
    set_param(handles(k),'Position',[x y x+85 y+65]);
end
ps = get_param(step,'PortHandles');
pc = get_param(input,'PortHandles');
add_line(mdl,ps.Outport(1),pc.Inport(1),'autorouting','on');
simscape.addConnection(input,singlePort(input),supply,'vT');
simscape.addConnection(supply,'p',current,'p');
simscape.addConnection(current,'n',heater,'p');
simscape.addConnection(supply,'n',heater,'n');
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

% Keep all four sensors independent of the model under test.
sensors = [probe current flux probe2];
ports = {'T','I','H','T'};
units = {'K','A','W','K'};
names = {'Temperature','Current','Loss','Case'};
for k = 1:4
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
out = sim(mdl,'ReturnWorkspaceOutputs','on');
PAIR061 = [out.get('tout') out.get('yout')];
assert(isequal(size(PAIR061),[10001 5]) && all(isfinite(PAIR061),'all'));
assert(max(abs(PAIR061(:,1)-(0:10000)'*5e-6)) < 1e-12);
assert(max(abs(PAIR061(1,[2 5])-300))<1e-6 && PAIR061(1,3)<2.1);
assert(PAIR061(end,3)>7.9 && PAIR061(end,2)>PAIR061(end,5));
save('joule061.mat','PAIR061','-v7');
end

function name = singlePort(block)
ports = simscape.connectionPortProperties(block);
assert(isscalar(ports),'Expected exactly one physical port on %s',getfullname(block));
name = ports.Name;
end
