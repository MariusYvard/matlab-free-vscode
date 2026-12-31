function mechanical073
% Independent Simscape Foundation realization: the variable damper is an
% ideal force source driven by a velocity sensor and a physical product.
mdl='mfv_mechanical073';
new_system(mdl);
cleanup=onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode14x','FixedStep','5e-5', ...
    'StopTime','1','SaveTime','on','TimeSaveName','tout', ...
    'SaveOutput','on','SaveFormat','Array','OutputSaveName','yout', ...
    'LimitDataPoints','off','Decimation','1');
elements='fl_lib/Mechanical/Translational Elements/';
sensor='fl_lib/Mechanical/Mechanical Sensors/Ideal Translational Motion Sensor';
front=add_block([elements 'Mass'],[mdl '/Carriage'],'mass','1', ...
    'v','1','v_specify','on','v_priority','High');
% The default velocity target on a new Mass is not compatible with the
% common moving node. Give both masses the same target, one high priority.
cargo=add_block([elements 'Mass'],[mdl '/Cargo'],'mass','1', ...
    'v','1','v_specify','on','v_priority','Low');
rear=add_block([elements 'Mass'],[mdl '/Trailer'],'mass','1', ...
    'v','0','v_specify','on','v_priority','High');
spring=add_block([elements 'Translational Spring'],[mdl '/Spring'],'spr_rate','6', ...
    'x','0','x_specify','on','x_priority','High');
ground=add_block([elements 'Mechanical Translational Reference'],[mdl '/Ground']);
config=add_block('nesl_utility/Solver Configuration',[mdl '/Solver']);
force=add_block('fl_lib/Mechanical/Mechanical Sources/Ideal Force Source',[mdl '/Actuator']);
relative=add_block(sensor,[mdl '/Relative']);
multiply=add_block('fl_lib/Physical Signals/Functions/PS Product',[mdl '/Force']);
probeA=add_block(sensor,[mdl '/Front']);
probeB=add_block(sensor,[mdl '/Rear']);
step=add_block('simulink/Sources/Step',[mdl '/Coupling'], ...
    'Time','0.375','Before','0','After','3','SampleTime','5e-5');
command=add_block('nesl_utility/Simulink-PS Converter',[mdl '/Command'], ...
    'Unit','N*s/m','FilteringAndDerivatives','zero');
handles=[front cargo spring rear config relative force probeA probeB ground step command multiply];
for k=1:numel(handles)
    x=50+175*mod(k-1,5);
    y=60+150*floor((k-1)/5);
    set_param(handles(k),'Position',[x y x+85 y+65]);
end
simscape.addConnection(front,'M',cargo,'M');
simscape.addConnection(front,'M',spring,'R');
simscape.addConnection(rear,'M',spring,'C');
simscape.addConnection(front,'M',config,singlePort(config));
simscape.addConnection(front,'M',relative,'R');
simscape.addConnection(rear,'M',relative,'C');
simscape.addConnection(front,'M',force,'C');
simscape.addConnection(rear,'M',force,'R');
simscape.addConnection(front,'M',probeA,'R');
simscape.addConnection(rear,'M',probeB,'R');
simscape.addConnection(probeA,'C',ground,singlePort(ground));
simscape.addConnection(probeB,'C',ground,singlePort(ground));
add_line(mdl,'Coupling/1','Command/1','autorouting','on');
simscape.addConnection(command,singlePort(command),multiply,'I1');
simscape.addConnection(relative,'V',multiply,'I2');
simscape.addConnection(multiply,'O',force,'S');
sensors=[probeA probeB];
names={'SpeedA','SpeedB'};
for k=1:2
    y=70+140*k;
    converter=add_block('nesl_utility/PS-Simulink Converter', ...
        [mdl '/Read' names{k}],'Unit','m/s','Position',[920 y 1010 y+45]);
    output=add_block('simulink/Sinks/Out1',[mdl '/' names{k}], ...
        'Port',num2str(k),'Position',[1090 y 1160 y+30]);
    simscape.addConnection(sensors(k),'V',converter,singlePort(converter));
    pc=get_param(converter,'PortHandles');
    po=get_param(output,'PortHandles');
    add_line(mdl,pc.Outport(1),po.Inport(1),'autorouting','on');
end
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out=sim(mdl,'ReturnWorkspaceOutputs','on');
motion=[out.get('tout') out.get('yout')];
save([mdl '.mat'],'motion','-v7');
fprintf('Simscape %s, %d rows by %d columns\n',mdl,size(motion,1),size(motion,2));
assert(isequal(size(motion),[20001 3]) && all(isfinite(motion),'all'));
residual=max(abs(2*motion(:,2)+motion(:,3)-2));
fprintf('Speeds at t=0 (%.12g, %.12g), t=1 (%.12g, %.12g), max momentum residual %.12g\n', ...
    motion(1,2),motion(1,3),motion(end,2),motion(end,3),residual);
assert(residual<1e-7);
end

function name=singlePort(block)
ports=simscape.connectionPortProperties(block);
assert(isscalar(ports),'Expected exactly one physical port on %s',getfullname(block));
name=ports.Name;
end
