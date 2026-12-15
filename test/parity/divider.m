function divider
generate(false,false);
generate(true,false);
generate(false,true);
generate(true,true);
generate(false,false,true);
generate(false,false,false,true);
end

function generate(ac,milli,reverse,diode)
if nargin<4, diode=false; end
if nargin<3, reverse=false; end
% Produce a native physical network with two resistors and a voltage probe.
if diode, mdl='mfv_diode'; elseif reverse, mdl='mfv_reverse'; elseif ac && milli, mdl = 'mfv_kilovolts'; elseif ac, mdl = 'mfv_ac'; elseif milli, mdl = 'mfv_millivolts'; else, mdl = 'mfv_divider'; end
new_system(mdl);
cleanup = onCleanup(@() close_system(mdl,0));
set_param(mdl,'SolverType','Fixed-step','Solver','ode14x','FixedStep','0.01', ...
    'StopTime','0.2','SaveOutput','on','SaveFormat','Array','OutputSaveName','yout');
elements = 'fl_lib/Electrical/Electrical Elements/';
if ac
    s = add_block('fl_lib/Electrical/Electrical Sources/AC Voltage Source',[mdl '/Supply'],'amp','12','frequency','5','shift','30');
    if milli
        set_param(s,'amp_unit','kV','amp','0.012','frequency_unit','kHz','frequency','0.005');
    end
else
    s = add_block('fl_lib/Electrical/Electrical Sources/DC Voltage Source',[mdl '/Supply'],'v0','12');
end
a = add_block([elements 'Resistor'],[mdl '/First'],'R','1000');
if diode
    b = add_block([elements 'Diode'],[mdl '/Second'],'Vf','0.65','Ron','0.25','Goff','1e-7');
else
    b = add_block([elements 'Resistor'],[mdl '/Second'],'R','2000');
end
if reverse
    set_param(s,'v0','-5');
    set_param(a,'R_unit','kOhm','R','3');
    set_param(b,'R','1000');
end
g = add_block([elements 'Electrical Reference'],[mdl '/Ground']);
v = add_block('fl_lib/Electrical/Electrical Sensors/Voltage Sensor',[mdl '/Probe']);
c = add_block('nesl_utility/PS-Simulink Converter',[mdl '/Readout'],'Unit','V');
if milli, set_param(c,'Unit','mV'); end
h = add_block('nesl_utility/Solver Configuration',[mdl '/Configuration']);
y = add_block('simulink/Sinks/Out1',[mdl '/Voltage']);
handles = [s a b g v c h y];
for i=1:numel(handles)
    x = 70 + 175*mod(i-1,4);
    t = 90 + 190*floor((i-1)/4);
    set_param(handles(i),'Position',[x t x+70 t+50]);
end
P = @(block) get_param(block,'PortHandles');
ps=P(s); pa=P(a); pb=P(b); pg=P(g); pv=P(v); pc=P(c); ph=P(h); py=P(y);
wire = @(first,last) add_line(mdl,first,last,'autorouting','on');
wire(ps.LConn(1),pa.LConn(1));
wire(pa.RConn(1),pb.LConn(1));
wire(pa.RConn(1),pv.LConn(1));
wire(ps.RConn(1),pb.RConn(1));
wire(ps.RConn(1),pg.LConn(1));
wire(ps.RConn(1),pv.RConn(2));
wire(ps.RConn(1),ph.RConn(1));
wire(pv.RConn(1),pc.LConn(1));
wire(pc.Outport(1),py.Inport(1));
save_system(mdl,fullfile(pwd,[mdl '.slx']));
out = sim(mdl,'ReturnWorkspaceOutputs','on');
voltage = out.get('yout');
if diode
    expected = (12*0.25+1000*0.65*(1-0.25e-7))/(1000+0.25);
    assert(numel(voltage)==21 && all(abs(voltage-expected)<1e-7,'all'));
    save('diode_output.mat','voltage','-v7');
    return
end
if reverse
    assert(numel(voltage)==21 && all(abs(voltage+1.25)<1e-7,'all'));
    save('reverse_output.mat','voltage','-v7');
    return
end
if ac && milli
    assert(numel(voltage)==21 && abs(voltage(1)-4000)<1e-6);
    save('kilovolts_output.mat','voltage','-v7');
    return
end
if ac
    assert(numel(voltage)==21);
    save('ac_output.mat','voltage','-v7');
    return
end
if milli
    assert(all(abs(voltage-8000)<1e-6,'all') && numel(voltage)==21);
    save('millivolts_output.mat','voltage','-v7');
    return
end
assert(all(abs(voltage-8)<1e-8,'all') && numel(voltage)==21);
save('divider_output.mat','voltage','-v7');
end
