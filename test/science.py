"""Independent CLI checks for the 0.9 scientific and table operations."""
from pathlib import Path
import tempfile
import subprocess
import numpy as np
from scipy import io
import openpyxl

root = Path(__file__).resolve().parents[1]
exe = root / 'core/target/release/mfv-core'
rng = np.random.default_rng(864)

def cli(script, *args):
    subprocess.run([exe, 'run', script, *args], check=True, timeout=30)

def close(actual, expected):
    np.testing.assert_allclose(actual, expected, rtol=2e-7, atol=2e-9)

with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    script = folder / 'test.m'
    src = folder / 'data.mat'
    script.write_text("""[U,S,V]=svd(A);
P=pinv(A); R=rank(A); sigma=svd(A);
[W,D]=eig(B); delta=det(B);
[T,Y]=ode45(@(t,y) -2*y,linspace(0,2,23),1);
q=integral(@(x) exp(-x),0,1); z=fzero(@cos,[1 2]);
M=tensor(:,:,2); person=staff(2).id;""")
    for case,(r,c) in enumerate([(4,3),(3,5),(3,3),(6,2),(4,6),(5,5)]):
        a = rng.normal(size=(r,c))
        b = rng.normal(size=(r,r))
        if case % 2:
            a = a + 1j*rng.normal(size=a.shape)
            b = b + 1j*rng.normal(size=b.shape)
        tensor = rng.normal(size=(2,3,4))
        staff = np.array([('Ada',1),('Bob',2)], dtype=[('name','O'),('id','O')])
        io.savemat(src, {'A':a, 'B':b, 'tensor':tensor, 'staff':staff}, do_compression=True)
        dst = folder / f'out{case}.mat'
        cli(script,'--load',src,'--save',dst)
        d=io.loadmat(dst)
        close(d['U']@d['S']@d['V'].conj().T,a)
        close(d['U'].conj().T@d['U'],np.eye(r))
        close(d['V'].conj().T@d['V'],np.eye(c))
        close(d['sigma'][:,0],np.linalg.svd(a,compute_uv=False))
        close(d['P'],np.linalg.pinv(a))
        close(d['R'],np.linalg.matrix_rank(a))
        close(d['delta'],np.linalg.det(b))
        close(b@d['W'],d['W']@d['D'])
        close(d['T'][:,0],np.linspace(0,2,23))
        close(d['Y'],np.exp(-2*d['T']))
        close(d['q'],1-np.exp(-1))
        close(d['z'],np.pi/2)
        close(d['M'],tensor[:,:,1])
        close(d['tensor'],tensor)
        close(d['person'],2)
        assert d['staff']['name'][0,1].item()=='Bob'
    print('96 checks of scientific scripts, MAT tensor and struct arrays passed')

    x = rng.normal(size=(12,30))
    book = openpyxl.Workbook()
    for row in x:
        book.active.append(row.tolist())
    book.save(folder/'input.xlsx')
    script.write_text('result=data.*2;')
    cli(script,'--load',folder/'input.xlsx','--save',folder/'data.csv','--variable','result')
    close(np.loadtxt(folder/'data.csv',delimiter=','),2*x)
    cli(script,'--load',folder/'data.csv','--save',folder/'result.xlsx','--variable','result')
    output = openpyxl.load_workbook(folder/'result.xlsx', read_only=True)
    close(np.asarray(list(output.active.values)),4*x)
    output.close()
    print('Excel to CSV and CSV to Excel verified with openpyxl')

    # Small, synthetic SLX archive with a branched signal and a linked subsystem.
    from zipfile import ZipFile, ZIP_DEFLATED
    import json
    model = folder / 'branches.slx'
    with ZipFile(model,'w',compression=ZIP_DEFLATED) as z:
        z.writestr('simulink/systems/system_root.xml', """<System>
          <Block SID="1" Name="A" BlockType="Gain"><P Name="Position">[1,2,3,4]</P></Block>
          <Block SID="2" Name="B" BlockType="Scope"/>
          <Block SID="3" Name="C" BlockType="SubSystem"><System Ref="system_3"/></Block>
          <Line><P Name="Src">1#out:1</P><Branch><P Name="Dst">2#in:1</P></Branch>
          <Branch><P Name="Dst">3#in:1</P></Branch></Line></System>""")
        z.writestr('simulink/systems/system_3.xml', '<System><Block Name="Nested" SID="4" BlockType="Gain"/></System>')
    systems = json.loads(subprocess.check_output([exe,'diagram',model]))['systems']
    assert len(systems)==2 and len(systems[0]['links'])==2
    assert systems[0]['blocks'][2]['ref']=='system_3'
    fig = folder/'saved.fig'
    io.savemat(fig, {'hgS_070000': {'type':'figure', 'children':{
        'type':'graph2d.lineseries', 'properties':{'XData':[[0,1]],'YData':[[3,4]],'Callback':'ignored'}}}})
    plots=json.loads(subprocess.check_output([exe,'figure',fig]))['plots']
    assert plots==[{'kind':'plot','x':[0,1],'y':[3,4],'z':None}]
    print('SLX branch and FIG numeric data verified')

    from scipy import signal
    with ZipFile(model,'w',compression=ZIP_DEFLATED) as z:
        z.writestr('simulink/systems/system_root.xml', """<System>
          <Block SID="1" Name="Step" BlockType="Step"><P Name="Time">0</P></Block>
          <Block SID="2" Name="Plant" BlockType="TransferFcn">
          <P Name="Numerator">[1 2 3]</P><P Name="Denominator">[2 5 8]</P></Block>
          <Block SID="3" Name="Scope" BlockType="Scope"/>
          <Line><P Name="Src">1#out:1</P><P Name="Dst">2#in:1</P></Line>
          <Line><P Name="Src">2#out:1</P><P Name="Dst">3#in:1</P></Line></System>""")
    sim = json.loads(subprocess.check_output([exe,'simulate',model,'4','0.005']))
    t = np.linspace(0,4,801)
    close(sim['time'], t)
    close(sim['traces'][0]['values'],signal.step(([1,2,3],[2,5,8]),T=t)[1])
    script.write_text("""t=0:0.005:4;
G=tf([1 2],[1 2 3]);
H=feedback(G,1);
u=cos(4*t);
y=lsim(G,u,t); z=step(H,t);
pulse=impulse(G,t);
f=filter([1 -0.5],[1 0.1 0.2],u);""")
    dst=folder/'responses.mat'
    cli(script,'--save',dst)
    result=io.loadmat(dst)
    g=([1,2],[1,2,3])
    close(result['y'][:,0],signal.lsim(g,np.cos(4*t),t)[1])
    close(result['z'][:,0],signal.step(([1,2],[1,3,5]),T=t)[1])
    close(result['pulse'][:,0],signal.impulse(g,T=t)[1])
    close(result['f'][0],signal.lfilter([1,-.5],[1,.1,.2],np.cos(4*t)))
    print('SLX direct feedthrough, lsim, step, impulse and filter match SciPy')
    io.savemat(fig, {'hgS_070000': {'type':'axes', 'properties':{'XLabel':{'String':'time'}},
        'children':{'type':'stair','properties':{'DisplayName':'Test','Color':[1.,0.,.5],
        'LineStyle':'--','XData':[1,2,3],'YData':[[4,1],[5,2],[6,3]]}}}})
    plots=json.loads(subprocess.check_output([exe,'figure',fig]))['plots']
    assert len(plots)==2 and plots[0]['y']==[4,5,6] and plots[1]['y']==[1,2,3]
    assert plots[0]['kind']=='stairs' and plots[1]['style']=='--' and plots[1]['title']=='Test · 2'
    assert plots[0]['xlabel']=='time' and plots[0]['color']=='#ff0080'
    print('Multi-column FIG series, labels and styles verified')

    # Independent state space, sampled response and complex frequency checks.
    a = np.array([[0.,1.],[-4.,-1.]])
    b = np.array([[0.],[4.]])
    c = np.array([[1.,0.]])
    d = np.zeros((1,1))
    sample_file = folder / 'sampled.mat'
    cli(root/'examples'/'sampled.m','--save',sample_file)
    data = io.loadmat(sample_file)
    ad,bd,cd,dd,ts=signal.cont2discrete((a,b,c,d),.05)
    for name,value in [('Ad',ad),('Bd',bd),('Cd',cd),('Dd',dd)]:
        close(data[name],value)
    dt,dy,dx=signal.dlsim((ad,bd,cd,dd,ts),np.ones(121))
    close(data['x'],dx)
    close(data['y'],dy)
    close(data['tout'][:,0],dt)
    freq_file = folder/'frequency.mat'
    cli(root/'examples'/'frequency.m','--save',freq_file)
    data = io.loadmat(freq_file)
    w = np.logspace(-1,2,401)
    s = 1j*w
    ref=(1.2+.5/s+.08*s/(1+.02*s))*4/(s*s+s+4)
    for key,value in [('re',ref.real),('im',ref.imag),('mag',abs(ref)),('phase',np.unwrap(np.angle(ref))*180/np.pi)]:
        assert data[key].shape == (1,1,len(w))
        close(data[key].ravel(),value)
    close(data['omega'].ravel(),w)
    script.write_text("""G=ss([0 1;-4 -1],[0;4],[1 0],0);
t=0:0.005:3;
[y,tout,x]=lsim(G,cos(t),t,[1;0]);
H=c2d(tf(4,[1 1 4]),0.05);
w=logspace(-1,1,100);
resp=freqresp(H,w);
[re,im]=nyquist(G,w);""")
    ssfile=folder/'ss.mat'
    cli(script,'--save',ssfile)
    data=io.loadmat(ssfile)
    t=np.linspace(0,3,601)
    _,y,x=signal.lsim((a,b,c,d),np.cos(t),t,X0=[1.,0.])
    close(data['x'],x)
    close(data['y'].ravel(),y)
    w=np.logspace(-1,1,100)
    def state_frequency(a,b,c,d,z):
        return np.array([(c@np.linalg.solve(point*np.eye(len(a))-a,b)+d).item() for point in z])
    close(data['resp'].ravel(),state_frequency(ad,bd,cd,dd,np.exp(1j*w*ts)))
    close(data['re'].ravel()+1j*data['im'].ravel(),state_frequency(a,b,c,d,1j*w))
    print('Continuous and sampled state trajectories, ZOH, PID, Bode and Nyquist verified')

    # Two independent XML systems within one SLX, nested port numbers and local IDs.
    with ZipFile(model,'w',compression=ZIP_DEFLATED) as z:
        z.writestr('simulink/systems/system_root.xml',"""<System>
          <Block SID="1" Name="A" BlockType="Constant"><P Name="Value">2</P></Block>
          <Block SID="2" Name="B" BlockType="Constant"><P Name="Value">7</P></Block>
          <Block SID="3" Name="Delta" BlockType="SubSystem"><System Ref="system_3"/></Block>
          <Block SID="4" Name="Signal" BlockType="Scope"/>
          <Line><P Name="Src">1#out:1</P><P Name="Dst">3#in:2</P></Line>
          <Line><P Name="Src">2#out:1</P><P Name="Dst">3#in:1</P></Line>
          <Line><P Name="Src">3#out:1</P><P Name="Dst">4#in:1</P></Line></System>""")
        z.writestr('simulink/systems/system_3.xml',"""<System>
          <Block SID="1" Name="Left" BlockType="Inport"/>
          <Block SID="2" Name="Right" BlockType="Inport"><P Name="Port">2</P></Block>
          <Block SID="3" Name="Diff" BlockType="Sum"><P Name="Inputs">+-</P></Block>
          <Block SID="4" Name="Result" BlockType="Outport"/>
          <Line><P Name="Src">1#out:1</P><P Name="Dst">3#in:1</P></Line>
          <Line><P Name="Src">2#out:1</P><P Name="Dst">3#in:2</P></Line>
          <Line><P Name="Src">3#out:1</P><P Name="Dst">4#in:1</P></Line></System>""")
    result=json.loads(subprocess.check_output([exe,'simulate',model,'1','.1']))
    close(result['traces'][0]['values'],np.full(11,5.))
    io.savemat(fig, {'hgS_070000': {'type':'axes', 'properties':{'XScale':'log','YDir':'reverse'},
        'children':{'type':'line','properties':{'LineWidth':1.5,'Marker':'o','MarkerSize':6.,
        'XData':[1,10,100],'YData':[4,5,6]}}}})
    plot=json.loads(subprocess.check_output([exe,'figure',fig]))['plots'][0]
    assert plot['marker']=='o' and plot['markerSize']==4 and plot['width']==2
    assert plot['logX'] and plot['reverseY']
    print('SLX subsystem interfaces and FIG axis scales and markers verified')

    ssfile=folder/"mimo.mat"
    # A rectangular feedthrough and two simultaneous inputs catch transposed pages.
    script.write_text("""A=[-1 0.6;-0.5 -1.5]; B=[1 0.2;0.3 1]; C=[1 0;0 1;1 -1];
D=[0 0.2;0 0;-0.1 0];
G=ss(A,B,C,D);
H=c2d(G,0.01);
[Ad,Bd,Cd,Dd,Ts]=ssdata(H);
t=0:0.01:2;
u=[sin(t);cos(t)]';
[y,tt,x]=lsim(G,u,t,[0.5;-0.2]);
[yd,td,xd]=lsim(H,u,t,[0.5;-0.2]);
[ys,ts,xs]=step(H,t);
Yi=impulse(H,t);
K=dcgain(G);
w=logspace(-2,2,51);
F=freqresp(G,w);
[mag,phase]=bode(G,w);
[re,im]=nyquist(H,w);""")
    cli(script,'--save',ssfile)
    data=io.loadmat(ssfile)
    a,b,c,d=[data[k] for k in 'ABCD']
    ad,bd,cd,dd,ts=signal.cont2discrete((a,b,c,d),.01)
    for k,target in zip(['Ad','Bd','Cd','Dd','Ts'],[ad,bd,cd,dd,ts]):
        close(data[k],target)
    t=np.linspace(0,2,201)
    u=np.stack([np.sin(t),np.cos(t)],axis=1)
    for suffix,(_,y,x) in [('',signal.lsim((a,b,c,d),u,t,X0=[.5,-.2])),
                          ('d',signal.dlsim((ad,bd,cd,dd,ts),u,x0=[.5,-.2]))]:
        close(data['y'+suffix],y)
        close(data['x'+suffix],x)
    for j in range(2):
        u=np.zeros((len(t),2))
        u[:,j]=1
        _,y,x=signal.dlsim((ad,bd,cd,dd,ts),u)
        close(data['ys'][:,:,j],y)
        close(data['xs'][:,:,j],x)
        u[1:,j]=0
        close(data['Yi'][:,:,j],signal.dlsim((ad,bd,cd,dd,ts),u/ts)[1])
    close(data['K'],d-c@np.linalg.solve(a,b))
    w=np.logspace(-2,2,51)
    for system,z,computed in [((a,b,c,d),1j*w,data['F']),((ad,bd,cd,dd),np.exp(1j*w*ts),data['re']+1j*data['im'])]:
        aa,bb,cc,dd=system
        target=np.stack([cc@np.linalg.solve(v*np.eye(2)-aa,bb)+dd for v in z],axis=2)
        close(computed,target)
    close(data['mag']*np.exp(1j*np.deg2rad(data['phase'])),data['F'])
    print('MIMO real and complex responses, orientations, states and gains verified')

    for lower,upper in [('YNegativeDelta','YPositiveDelta'),('LData','UData')]:
        io.savemat(fig, {'hgS_070000': {'type':'errorbarseries', 'properties':{'XData':[1,2,3],
            'YData':[4,5,6],lower:[1,2,3],upper:[2,1,1]}}})
        plot=json.loads(subprocess.check_output([exe,'figure',fig]))['plots'][0]
        assert plot['intervals']=={'lower':[3,3,3],'upper':[6,6,7]}
    print('FIG error bars verified')

    # A sampled chart inside an SLX, exercised through the parent rather than a synthetic machine.
    with ZipFile(model,'w',compression=ZIP_DEFLATED) as z:
        z.writestr('simulink/systems/system_root.xml', """<System>
          <Block BlockType="SubSystem" Name="pick" SID="1"><P Name="SFBlockType">Chart</P><System Ref="system_1"/></Block>
          <Block BlockType="Step" Name="Step" SID="2"><P Name="Time">0.2</P></Block>
          <Block BlockType="Scope" Name="Result" SID="3"/>
          <Line><P Name="Src">2#out:1</P><P Name="Dst">1#in:1</P></Line>
          <Line><P Name="Src">1#out:1</P><P Name="Dst">3#in:1</P></Line></System>""")
        z.writestr('simulink/systems/system_1.xml', """<System><Block BlockType="Inport" Name="x" SID="1"/>
          <Block BlockType="Outport" Name="y" SID="2"/><Block BlockType="S-Function" Name="untouched" SID="3"/></System>""")
        z.writestr('simulink/stateflow/chart_1.xml', """<chart><P Name="name">pick</P><Children>
          <data name="x"><P Name="scope">INPUT_DATA</P></data><data name="y"><P Name="scope">OUTPUT_DATA</P></data>
          <state SSID="1"><P Name="type">OR_STATE</P><P Name="labelString">Idle\nentry: y=0;</P></state>
          <state SSID="2"><P Name="type">OR_STATE</P><P Name="labelString">On\nentry: y=5;</P></state>
          <transition><src/><dst><P Name="SSID">1</P></dst></transition>
          <transition><src><P Name="SSID">1</P></src><dst><P Name="SSID">2</P></dst>
          <P Name="labelString">[rise(x)]</P><P Name="executionOrder">1</P></transition>
          <transition><src><P Name="SSID">2</P></src><dst><P Name="SSID">1</P></dst>
          <P Name="labelString">[after(3,tick)]</P><P Name="executionOrder">1</P></transition></Children></chart>""")
    sim=json.loads(subprocess.check_output([exe,'simulate',model,'.8','.1']))
    close(sim['traces'][0]['values'],[0,0,5,5,5,0,0,0,0])
    for kind,props in [('histogram',{'BinEdges':[0,1,4],'BinCounts':[2,5]}),
                       ('polarplot',{'ThetaData':[0,np.pi/2],'RData':[1,2]})]:
        io.savemat(fig, {'hgS_070000': {'type':kind, 'properties':props}}, do_compression=True)
        plot=json.loads(subprocess.check_output([exe,'figure',fig]))['plots'][0]
        if kind=='histogram':
            close(plot['edges'],[0,1,4])
            close(plot['x'],[.5,2.5])
            close(plot['y'],[2,5])
        else:
            close(plot['x'],[1,0])
            close(plot['y'],[0,2])
    dst=folder/'signals.mat'
    x=rng.normal(size=31)+1j*rng.normal(size=31)
    io.savemat(src,{'x':x})
    script.write_text("h=hamming(7); c=conv(x,h'); r=xcorr(x); a=rms(x);")
    cli(script,'--load',src,'--save',dst)
    data=io.loadmat(dst)
    close(data['c'].ravel(),np.convolve(x,np.hamming(7)))
    close(data['r'].ravel(),np.correlate(x,x,'full'))
    close(data['a'].item(),np.sqrt(np.mean(np.abs(x)**2)))
    print('Sampled chart, FIG bins, polar coordinates and complex signals verified')

    # A default child and a timed parent exit. At tick 5 both transitions
    # are eligible. The parent must win even after a child changed at tick 3.
    with ZipFile(model) as z:
        parts={name:z.read(name) for name in z.namelist()}
    chart='simulink/stateflow/chart_1.xml'
    xml=parts[chart].decode()
    parts[chart]=xml.replace('On\nentry: y=5;</P>',"""On</P><Children>
        <state SSID="3"><P Name="labelString">Low\nentry: y=3;</P></state>
        <state SSID="4"><P Name="labelString">High\nentry: y=9;</P></state>
        <transition><src/><dst><P Name="SSID">3</P></dst></transition>
        <transition><src><P Name="SSID">3</P></src><dst><P Name="SSID">4</P></dst>
        <P Name="labelString">[after(1,tick)]</P><P Name="executionOrder">1</P></transition>
        <transition><src><P Name="SSID">4</P></src><dst><P Name="SSID">3</P></dst>
        <P Name="labelString">[after(2,tick)]</P><P Name="executionOrder">1</P></transition>
        </Children>""").encode()
    with ZipFile(model,'w',compression=ZIP_DEFLATED) as z:
        for name,value in parts.items():
            z.writestr(name,value)
    sim=json.loads(subprocess.check_output([exe,'simulate',model,'.8','.1']))
    close(sim['traces'][0]['values'],[0,0,3,9,9,0,0,0,0])
    from scipy import signal
    for name in ['filtre','raide']:
        dst=folder/(name+'.mat')
        cli(root/'examples'/(name+'.m'),'--save',dst)
        data=io.loadmat(dst)
        if name=='filtre':
            freq,response=signal.freqz([.2],[1,-.8],worN=256,fs=1000)
            close(data['f'].ravel(),freq)
            close(data['H'].ravel(),response)
            close(data['h'].ravel(),.2*.8**np.arange(40))
            close(data['t'].ravel(),np.arange(40)/1000)
            gain=20*np.log10(abs(response))
            close(data['niveau'].item(),np.median(gain))
            close(data['dispersion'].item(),np.var(gain,ddof=1))
        else:
            t=data['T'].ravel()
            np.testing.assert_allclose(data['Y'].ravel(),np.cos(t)-np.exp(-1000*t),atol=2e-6)
    script.write_text("""b=blackman(17); w=bartlett(6); n=nextpow2([0 1 3 8]);
v=sinc([-1 0 0.5]); p=pow2db([1 100]); q=db2pow(p); g=db2mag([-20 0 20]);
[T,Y]=ode23tb(@(t,y) [-500*y(1); -y(2)],linspace(0,1,11),[1;1]);""")
    dst=folder/'extra.mat'
    cli(script,'--save',dst)
    d=io.loadmat(dst)
    for k,target in [('b',np.blackman(17)),('w',np.bartlett(6)),('n',[0,0,2,3]),
                     ('v',np.sinc([-1,0,.5])),('p',[0,20]),('q',[1,100]),('g',[.1,1,10])]:
        close(d[k].ravel(),target)
    np.testing.assert_allclose(d['Y'],np.exp(-d['T']*np.array([[500,1]])),atol=2e-5)
    print('Nested Stateflow, TR-BDF2, DSP and statistics verified')

    # Two independent AND regions, deliberately opposite to output port order.
    base = 'simulink/systems/system_root.xml'
    child = 'simulink/systems/system_1.xml'
    parts[base] = parts[base].replace(b'</System>', b"""<Block BlockType="Scope" Name="Second" SID="4"/>
      <Line><P Name="Src">1#out:2</P><P Name="Dst">4#in:1</P></Line></System>""")
    parts[child] = parts[child].replace(b'</System>', b"""<Block BlockType="Outport" Name="z" SID="4"><P Name="Port">2</P></Block></System>""")
    def region(order, out, high, duration):
        return f"""<state SSID="{order}0"><P Name="type">AND_STATE</P><P Name="labelString">Group{order}</P>
        <P Name="executionOrder">{order}</P><Children>
        <state SSID="{order}1"><P Name="type">OR_STATE</P><P Name="labelString">Idle\nentry: {out}=0;</P></state>
        <state SSID="{order}2"><P Name="type">OR_STATE</P><P Name="labelString">On\nentry: {out}={high};</P></state>
        <transition><src/><dst><P Name="SSID">{order}1</P></dst></transition>
        <transition><src><P Name="SSID">{order}1</P></src><dst><P Name="SSID">{order}2</P></dst>
        <P Name="labelString">[rise(x)]</P><P Name="executionOrder">1</P></transition>
        <transition><src><P Name="SSID">{order}2</P></src><dst><P Name="SSID">{order}1</P></dst>
        <P Name="labelString">[after({duration},tick)]</P><P Name="executionOrder">1</P></transition>
        </Children></state>"""
    parts[chart] = ("""<chart><P Name="name">pick</P><P Name="decomposition">SET_STATE</P><Children>
        <data name="x"><P Name="scope">INPUT_DATA</P></data><data name="y"><P Name="scope">OUTPUT_DATA</P></data>
        <data name="z"><P Name="scope">OUTPUT_DATA</P></data>""" +
        region(2,'y',5,3)+region(1,'z',6,2)+'</Children></chart>').encode()
    with ZipFile(model,'w',compression=ZIP_DEFLATED) as z:
        for name,value in parts.items():
            z.writestr(name,value)
    sim=json.loads(subprocess.check_output([exe,'simulate',model,'.8','.1']))
    traces={t['scope']:t['values'] for t in sim['traces']}
    close(traces['Result'],[0,0,5,5,5,0,0,0,0])
    close(traces['Second'],[0,0,6,6,0,0,0,0,0])

    io.savemat(fig, {'hgS_070000': {'type':'quiver', 'properties':{'XData':[1,2,3],'YData':[4,5],
        'UData':[[1,2,3],[4,5,6]], 'VData':np.ones((2,3))}}}, do_compression=True)
    field=json.loads(subprocess.check_output([exe,'figure',fig]))['plots'][0]
    assert field['kind']=='quiver'
    close(field['x'],[1,1,2,2,3,3])
    close(field['y'],[4,5,4,5,4,5])
    close(field['u'],[1,4,2,5,3,6])
    for name in ['contraintes','spectre']:
        dst=folder/(name+'.mat')
        cli(root/'examples'/(name+'.m'),'--save',dst)
        d=io.loadmat(dst)
        if name=='contraintes':
            np.testing.assert_allclose(d['Y'],np.exp(-d['t']*np.array([[1,2]])),atol=2e-5)
        else:
            x=d['x'].ravel()
            f,p=signal.welch(x,100,np.hanning(32),32,16,64,detrend=False)
            g,q=signal.periodogram(x,100,detrend=False)
            for k,expected in [('P',p),('f',f),('Q',q),('g',g)]:
                close(d[k].ravel(),expected)
    print('Parallel regions, implicit constraints, Welch PSD and quiver FIG verified')

    # The optional native relay runs elsewhere. Verify its MAT boundary here.
    script.write_text("args = {3,4};")
    request=folder/'request.mat'
    cli(script,'--save',request)
    args=io.loadmat(request)['args']
    assert args.shape==(1,2) and args[0,0].item()==3 and args[0,1].item()==4
    response=folder/'response.mat'
    io.savemat(response,{'out1':5.0},do_compression=True)
    script.write_text("doubleResult = 2*out1;")
    check=folder/'response-check.mat'
    cli(script,'--load',response,'--save',check)
    assert io.loadmat(check)['doubleResult'].item()==10
    print('MAT relay boundary verified with SciPy, without invoking MATLAB')

    # Retain row orientation, even kernel centering and Hermitian reconstruction.
    for case, n in enumerate((255, 256, 257, 512, 2048, 8192, 65536)):
        x = rng.normal(size=(1, n))
        a = rng.normal(size=(9, 7)) + 1j*rng.normal(size=(9, 7))
        k = rng.normal(size=(2+case%2, 3+case%3))
        io.savemat(src, {'x':x, 'a':a, 'k':k})
        script.write_text("""f=fft(x); restored=ifft(f,'symmetric'); h=hilbert(x);
whole=conv2(a,k); center=conv2(a,k,'same'); inside=conv2(a,k,'valid');""")
        dst = folder / f'spectral-{case}.mat'
        cli(script,'--load',src,'--save',dst)
        d = io.loadmat(dst)
        whole = signal.convolve2d(a,k)
        row,col = k.shape[0]//2,k.shape[1]//2
        expected = dict(f=np.fft.fft(x), restored=x, h=signal.hilbert(x),
                        whole=whole, center=whole[row:row+9,col:col+7],
                        inside=signal.convolve2d(a,k,mode='valid'))
        for key,value in expected.items():
            assert d[key].shape == value.shape
            close(d[key],value)
    print("42 FFT, analytic signal and convolution comparisons passed")

    # Compare rolling windows to independent slices, including an even window.
    for case,(rows,cols) in enumerate([(9,7),(33,32),(8,12),(15,17)]):
        a = rng.standard_normal((rows,cols)) + 1j*rng.standard_normal((rows,cols))
        x = rng.standard_normal((rows,cols))
        initial = rng.standard_normal((2,cols))
        io.savemat(src,dict(a=a,x=x,zi=initial))
        script.write_text("""ma=movmean(a,4); ms=movsum(a,[1 2],2);
trim=movmean(a,[3 0],1,'Endpoints','discard');
d=diff(a,3,2);
[bq,zf]=filter([0.25 0.125],[2 -1 0.25],x,zi);""")
        dst=folder/f'windows-{case}.mat'
        cli(script,'--load',src,'--save',dst)
        d=io.loadmat(dst)
        bq,zf=signal.lfilter([0.25,0.125],[2,-1,0.25],x,axis=0,zi=initial)
        expected=dict(ma=np.stack([a[max(0,i-2):i+2].mean(axis=0) for i in range(rows)]),
                      ms=np.stack([a[:,max(0,j-1):j+3].sum(axis=1) for j in range(cols)],axis=1),
                      trim=np.stack([a[i:i+4].mean(axis=0) for i in range(rows-3)]),
                      d=np.diff(a,n=3,axis=1),bq=bq,zf=zf)
        for key,value in expected.items():
            assert d[key].shape==value.shape
            close(d[key],value)
    print("24 rolling window, difference and filter comparisons passed")
