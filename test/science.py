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
