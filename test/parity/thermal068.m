function thermal068
% The radiation shield has no heat capacity. Its temperature follows from
% the balances of three coupled junctions in the second physical network.
if ~isfile('mfv_thermal_sim066.slx'), sim066; end
mdl = 'mfv_thermal068';
copyfile('mfv_thermal_sim066.slx',[mdl '.slx'],'f');
load_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
base = 'fl_lib/Thermal/';
rad = [base 'Thermal Elements/Radiative Heat Transfer'];
handle = @(name) get_param([mdl '/' name],'Handle');
incoming = add_block(rad,[mdl '/Upper radiation'],'area','1','rad_tr_coeff','4e-9', ...
    'Position',[3710 570 3790 630]);
outgoing = add_block(rad,[mdl '/Plate radiation'],'area','1','rad_tr_coeff','2e-9', ...
    'Position',[3960 570 4040 630]);
wall = add_block([base 'Thermal Elements/Thermal Resistance'],[mdl '/Shield return'], ...
    'resistance','1.25','Position',[3860 730 3940 790]);
flow = add_block([base 'Thermal Sensors/Heat Flow Rate Sensor'],[mdl '/Incident radiation'], ...
    'Position',[3510 570 3590 630]);
probe = add_block([base 'Thermal Sensors/Temperature Sensor'],[mdl '/Shield temperature'], ...
    'Position',[3850 880 3930 940]);
simscape.addConnection(handle('Contact1'),'B',flow,'A');
simscape.addConnection(flow,'B',incoming,'A');
simscape.addConnection(incoming,'B',outgoing,'A');
simscape.addConnection(incoming,'B',wall,'A');
simscape.addConnection(wall,'B',handle('Contact2'),'B');
simscape.addConnection(outgoing,'B',handle('Plate'),'M');
simscape.addConnection(incoming,'B',probe,'A');
zero = handle('Series zero');
simscape.addConnection(probe,'B',zero,singlePort(zero));
names = {'ShieldK','IncidentW'};
units = {'K','W'};
sensors = [probe flow];
ports = {'T','H'};
for i=1:2
    y = 700 + 140*i;
    converter = add_block('nesl_utility/PS-Simulink Converter',[mdl '/Read' names{i}], ...
        'Unit',units{i},'Position',[4110 y 4200 y+45]);
    simscape.addConnection(sensors(i),ports{i},converter,singlePort(converter));
    output = add_block('simulink/Sinks/Out1',[mdl '/' names{i}], ...
        'Port',num2str(34+i),'Position',[4350 y 4400 y+30]);
    pc = get_param(converter,'PortHandles');
    po = get_param(output,'PortHandles');
    add_line(mdl,pc.Outport(1),po.Inport(1),'autorouting','on');
end
save_system(mdl);
out = sim(mdl,'ReturnWorkspaceOutputs','on');
THERMAL068 = [out.get('tout') out.get('yout')];
assert(isequal(size(THERMAL068),[10001 37]) && all(isfinite(THERMAL068),'all'));
a=THERMAL068(:,26); b=THERMAL068(:,27); p=THERMAL068(:,28);
u=THERMAL068(:,33)+273.15; v=(THERMAL068(:,34)+459.67)/1.8;
w=THERMAL068(:,36); q=THERMAL068(:,37);
residuals = [a-u+(v-u)/2+(p-u)/2-q, b-v+(u-v)/2+(p-v)/4+(w-v)/1.25, ...
    q-(w-v)/1.25-2e-9*(w.^4-p.^4), q-4e-9*(u.^4-w.^4)];
assert(max(abs(residuals),[],'all')<1e-5 && max(abs(q))>1e-3);
save('thermal068.mat','THERMAL068','-v7');
end

function name=singlePort(block)
ports=simscape.connectionPortProperties(block);
assert(isscalar(ports));
name=ports.Name;
end
