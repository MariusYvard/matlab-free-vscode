"""Independent, offline interop tests. Run after cargo build --release."""
from pathlib import Path
import json
import subprocess
import tempfile
import zipfile
import numpy as np
import h5py
from scipy import io, sparse

root = Path(__file__).resolve().parents[1]
exe = root / 'core/target/release/mfv-core'


def cli(*args, ok=True):
    result = subprocess.run([exe, *args], capture_output=True, encoding='utf-8', timeout=12)
    assert (result.returncode == 0) == ok, (args, result.stderr)
    return result.stdout if ok else result.stderr


with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    script = folder / "calcul d'énergie.m"
    script.write_text(r"""X=A\B; P=A*B; Y=A(end:-1:1,2);
Z=sin(A).^2 + cos(A).^2;
R=norm2(A);
D=distance_points(A,B);
T=mean(A,2);
""", encoding='utf-8')
    rng = np.random.default_rng(42)
    for i in range(24):
        n = 2 + i % 8
        a, b = rng.normal(size=(2, n, n))
        src, dst = folder / 'in.mat', folder / f'out{i}.mat'
        io.savemat(src, {'A': a, 'B': b}, format='4' if i % 3 == 0 else '5',
                   do_compression=i % 3 == 1)
        cli('run', script, '--load', src, '--save', dst)
        got = io.loadmat(dst)
        for key, value in {
            'X': np.linalg.solve(a, b), 'P': a @ b, 'Y': a[::-1, 1:2],
            'Z': np.ones_like(a), 'R': np.linalg.norm(a, axis=1, keepdims=True),
            'D': np.linalg.norm(a[:, None] - b, axis=2), 'T': a.mean(axis=1, keepdims=True)
        }.items():
            np.testing.assert_allclose(got[key], value, atol=1e-10, rtol=1e-10)
    cli('run', script, '--load', src, '--save', dst, ok=False)
    io.savemat(src, {'I': np.array([3, -9], dtype='int16'), 'C': np.array([1+2j]),
                     'L': np.array([True, False]), 'S': {'name':'test'},
                     'huge':np.array([2**63+1], dtype='uint64')}, do_compression=True)
    info = {e['name']: e for e in json.loads(cli('inspect', src))}
    assert {k for k, e in info.items() if e['loaded']} == {'I', 'L', 'C', 'S'}
    assert info['C']['complex'] and info['S']['class'] == 'struct'
    assert info['I']['preview'] == '3\t-9\n'
    # Real/imaginary planes, function scope, cells, structures, and FFT axes.
    (folder/'analyse.m').write_text("""function [s, inverse] = analyse(A)
s = struct('title', 'essai');
s.spectrum = fft(A);
s.row = fft(A,[],2);
s.padded = fft(A,11,1);
s.crop = fft(A,2,2);
s.shift = fftshift(A);
s.unshift = ifftshift(A);
s.image = fft2(A,8,7);
s.phase = angle(A);
s.hermitian = A';
s.plain = A.';
inverse = ifft2(fft2(A));
end
""", encoding='utf-8')
    script.write_text("""[s,back] = analyse(A);
C = {'phase',s;back,A};
p = C{1,2}.spectrum;
z = complex(real(A),imag(A));
""",encoding='utf-8')
    for i, shape in enumerate([(3, 5), (5, 1), (1, 17), (8, 4), (13, 7), (7, 3)]):
        a = rng.normal(size=shape) + 1j*rng.normal(size=shape)
        io.savemat(src, {'A':a},format='4' if i%3==0 else '5',do_compression=i%3==1)
        dst = folder/f'spectrum{i}.mat'
        cli('run',script,'--load',src,'--save',dst)
        data = io.loadmat(dst,struct_as_record=False)
        fields = data['C'][0,1][0,0]
        axis = 0 if shape[0] != 1 else 1
        for key, expected in {
            'spectrum':np.fft.fft(a,axis=axis), 'row':np.fft.fft(a,axis=1),
            'padded':np.fft.fft(a,n=11,axis=0), 'crop':np.fft.fft(a,n=2,axis=1),
            'shift':np.fft.fftshift(a), 'unshift':np.fft.ifftshift(a),
            'image':np.fft.fft2(a,s=(8,7),axes=(0,1)), 'phase':np.angle(a),
            'hermitian':a.conj().T,'plain':a.T
        }.items():
            np.testing.assert_allclose(getattr(fields,key),expected,rtol=1e-10,atol=1e-10)
        np.testing.assert_array_equal(data['z'],a)
        np.testing.assert_allclose(data['C'][1,0],a,rtol=1e-10,atol=1e-10)
    script.write_text("disp(payload.cells{1,2}.name);disp(imag(payload.cells{1,1}));",encoding='utf-8')
    cells = np.empty((1,2),dtype=object)
    cells[0,0] = np.array([3+5j])
    cells[0,1] = {'name':'été'}
    io.savemat(src,{'payload':{'cells':cells}},do_compression=True)
    assert cli('run',script,'--load',src)=='été\n5\n'
    print('72 complex and Fourier comparisons, nested structures and cell arrays OK')
    book = folder / 'exemple.mlx'
    with zipfile.ZipFile(book, 'w', compression=zipfile.ZIP_DEFLATED) as z:
        z.writestr('matlab/document.xml', """
<w:document xmlns:w="urn:test"><w:p><w:r><w:t>ignore()</w:t></w:r></w:p>
<w:p><w:pPr><w:pStyle w:val="code"/></w:pPr><w:r><w:t><![CDATA[A=1;]]></w:t>
<w:t>disp(A&lt;2)</w:t></w:r></w:p></w:document>""")
        z.writestr('matlab/output.xml', 'ignore()')
    assert cli('extract', book) == 'A=1;disp(A<2)\n'
    with h5py.File(src, 'w', userblock_size=512) as h:
        ds = h.create_dataset('A', data=a.real.T, compression='gzip')
        ds.attrs['MATLAB_class'] = np.bytes_('double')
        for key,dtype,kind in [('B','<f8','double'),('D','<f4','single')]:
            values = np.empty(a.T.shape,dtype=[('real',dtype),('imag',dtype)])
            values['real'],values['imag'] = a.real.T,a.imag.T
            h.create_dataset(key,data=values,compression='gzip').attrs['MATLAB_class']=np.bytes_(kind)
    with src.open('r+b') as out:
        out.write(b'MATLAB 7.3 MAT-file'.ljust(124) + b'\0\x02IM')
    script.write_text('disp(A(2,1));disp(imag(B(2,1)));disp(real(D(2,1)))')
    result=cli('run', script, '--load', src)
    np.testing.assert_allclose(np.fromstring(result,sep=' '),[a.real[1,0],a.imag[1,0],np.float32(a.real[1,0])],rtol=1e-10)
    print('168 NumPy comparisons, mixed types, overwrite protection, MLX OK')

# Logical flags matter: numeric 0/1 arrays are not valid substitutes for masks.
with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    src, dst = folder / 'masks.mat', folder / 'values.mat'
    script = folder / 'filter.m'
    x = np.arange(-12., 12.).reshape(4, 6)
    mask = (x > -4) & (x < 6)
    io.savemat(src, {'X': x, 'M': mask, 'info': {'mask': mask}}, do_compression=True)
    script.write_text("""selected=X(M); nested=X(info.mask); valid=X>-4 & X<6;
[i,j,v]=find(valid); total=nnz(valid); X(~valid)=0;
power=arrayfun(@(x) x.^2,selected);
""")
    cli('run', script, '--load', src, '--save', dst)
    out = io.loadmat(dst, mat_dtype=True)
    idx = np.flatnonzero(mask.ravel(order='F'))
    selected = x.ravel(order='F')[idx, None]
    for key, expected in {
        'M': mask, 'valid': mask, 'selected': selected, 'nested': selected,
        'i': idx[:, None] % 4 + 1, 'j': idx[:, None] // 4 + 1, 'v': mask[mask,None],
        'total': [[mask.sum()]], 'X': np.where(mask,x,0), 'power': selected**2
    }.items():
        np.testing.assert_array_equal(out[key], expected, err_msg=key)
    for logical in (out['M'], out['valid'], out['v'], out['info']['mask'][0,0]):
        assert logical.dtype == np.bool_
    print('10 mask, indexing and anonymous function comparisons, MAT logical flags OK')

def compare_mat(a,b):
    if sparse.issparse(a) or sparse.issparse(b):
        assert sparse.issparse(a) and sparse.issparse(b)
        assert a.shape == b.shape
        # The corpus can store integer coefficients which MATLAB promotes
        # to double. Check the positions and values without densifying.
        left, right = a.tocsc(copy=True), b.tocsc(copy=True)
        for matrix in (left, right):
            matrix.sum_duplicates()
            matrix.eliminate_zeros()
            matrix.sort_indices()
        for field in ('indptr', 'indices', 'data'):
            np.testing.assert_array_equal(getattr(left, field), getattr(right, field))
        return
    # A scalar struct without any fields is represented by SciPy as [[None]].
    if a is None or b is None:
        assert a is None and b is None
        return
    if a.dtype.names:
        assert set(a.dtype.names)==set(b.dtype.names)
        for key in a.dtype.names:
            compare_mat(a[key],b[key])
    elif a.dtype.kind=='O':
        assert a.shape==b.shape
        for av,bv in zip(a.flat,b.flat):
            compare_mat(av,bv)
    else:
        np.testing.assert_array_equal(a,b)


# Fixtures shipped with the SciPy wheel, including files produced on Solaris.
corpus = Path(io.__file__).parent / 'matlab/tests/data'
files = sorted(corpus.glob('test*.mat'))
assert files, 'SciPy MAT corpus missing'
opened = imported = 0
for path in files:
    entries = json.loads(cli('inspect', path))
    assert entries, path
    if 'hdf5' in path.name:
        assert entries[0]['name']=='testdouble' and entries[0]['shape']==[1, 9]
        if not entries[0]['loaded']:
            print('Legacy HDF5 metadata only:', entries[0]['reason'])
    opened += 1
    if any(entry['loaded'] for entry in entries):
        imported += 1
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / 'copy.m'
            script.write_text('% roundtrip')
            dst = Path(tmp) / 'copy.mat'
            cli('run', script, '--load', path, '--save', dst)
            got = io.loadmat(dst)
            if 'hdf5' in path.name:
                with h5py.File(path) as h:
                    expected = {key: ds[()].T for key, ds in h.items()}
            else:
                expected = io.loadmat(path)
            for entry in entries:
                if entry['loaded']:
                    key = entry['name']
                    compare_mat(got[key], expected[key])
print(f'{opened}/{len(files)} MAT inspected, {imported} round-tripped, modern v7.3 import checked separately')

# Independent CSC writers and readers, including complex and empty columns.
with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    script = folder / 'sparse.m'
    script.write_text("G=S'*S; X=full(S); N=nnz(S);", encoding='utf-8')
    mat = sparse.csc_matrix([[1+2j, 0, 3], [0, 0, -4j], [7, 0, 0], [0, 0, 0]])
    for compress in (False, True):
        src, dst = folder / 'in.mat', folder / f'out{compress}.mat'
        io.savemat(src, {'S': mat, 'L': mat.astype(bool), 'E': sparse.csc_matrix((4, 3))},
                   do_compression=compress)
        cli('run', script, '--load', src, '--save', dst)
        got = io.loadmat(dst)
        for key, value in {'S': mat, 'L': mat.astype(bool), 'G': mat.conj().T @ mat,
                           'E': sparse.csc_matrix((4, 3))}.items():
            assert sparse.issparse(got[key])
            np.testing.assert_array_equal(got[key].toarray(), value.toarray())
        np.testing.assert_array_equal(got['X'], mat.toarray())
        assert got['N'].item() == mat.nnz
print('CSC interop passed')

# Independent coefficient and impulse-response checks for both pass types.
from scipy.signal import butter, lfilter
with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    script = folder / 'design.m'
    for n in (1, 2, 3, 5, 8, 12):
        for kind in ('low', 'high'):
            script.write_text(f"[b,a]=butter({n},0.38,'{kind}'); y=filter(b,a,[1 zeros(1,63)]);",encoding='utf-8')
            dst = folder / f'{kind}{n}.mat'
            cli('run',script,'--save',dst)
            got = io.loadmat(dst)
            b,a = butter(n,0.38,btype=kind)
            for key, expected in [('b',b),('a',a),('y',lfilter(b,a,np.eye(1,64)[0]))]:
                np.testing.assert_allclose(got[key],expected[None,:],atol=2e-10,rtol=1e-9)
    for n in range(1,7):
        for kind in ('bandpass','stop'):
            script.write_text(f"[b,a]=butter({n},[0.2 0.6],'{kind}'); y=filter(b,a,[1 zeros(1,63)]);",encoding='utf-8')
            dst = folder / f'{kind}{n}.mat'
            cli('run',script,'--save',dst)
            got = io.loadmat(dst)
            b,a = butter(n,[0.2,0.6],btype=kind)
            for key, expected in [('b',b),('a',a),('y',lfilter(b,a,np.eye(1,64)[0]))]:
                np.testing.assert_allclose(got[key],expected[None,:],atol=2e-10,rtol=1e-9)
print('24 Butterworth designs and impulse responses verified')

# Compare permuted, well-conditioned complex systems against independent dense solves.
with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    script = folder / 'solve.m'
    script.write_text(r"""X=A\B; Y=B'/A;
[x,flag,relres]=pcg(H,B(:,1),1e-10,100);
""",encoding='utf-8')
    rng = np.random.default_rng(27)
    for n in (3, 10, 32, 75):
        v = rng.normal(size=n-1) + 1j*rng.normal(size=n-1)
        h = np.diag(np.full(n,10.)) + np.diag(v,1) + np.diag(v.conj(),-1)
        a = h[rng.permutation(n)]
        b = rng.normal(size=(n,3)) + 1j*rng.normal(size=(n,3))
        src, dst = folder / 'in.mat', folder / f'solve{n}.mat'
        io.savemat(src,dict(A=sparse.csc_matrix(a),B=b,H=sparse.csc_matrix(h)))
        cli('run',script,'--load',src,'--save',dst)
        got = io.loadmat(dst)
        np.testing.assert_allclose(got['X'],np.linalg.solve(a,b),rtol=1e-11,atol=1e-12)
        np.testing.assert_allclose(got['Y'],np.linalg.solve(a.T,b.conj()).T,rtol=1e-11,atol=1e-12)
        np.testing.assert_allclose(got['x'],np.linalg.solve(h,b[:,0:1]),rtol=1e-8,atol=1e-10)
        assert got['flag'].item()==0 and got['relres'].item()<=1e-10
print('4 complex sparse systems checked in both directions and with PCG')

with tempfile.TemporaryDirectory() as tmp:
    from scipy import signal
    script = Path(tmp) / 'filters.m'
    dst = Path(tmp) / 'out.mat'
    script.write_text("""
lp=fir1(12,0.3);
hp=fir1(11,0.3,'high');
bp=fir1(15,[0.25 0.6]);
bs=fir1(13,[0.25 0.6],'stop');
x=cos((0:127)*0.13)+1i*sin((0:127)*0.47);
y=filtfilt([0.3 0.1],[2 -1.2 0.3],x);
z=filtfilt(lp,1,[real(x).' imag(x).']);
""", encoding='utf-8')
    cli('run', script, '--save', dst)
    wave = io.loadmat(dst)
    for var, taps, edge, mode in [
            ('lp', 13, .3, 'lowpass'), ('hp', 13, .3, 'highpass'),
            ('bp', 16, [.25, .6], 'bandpass'), ('bs', 15, [.25, .6], 'bandstop')]:
        expected = signal.firwin(taps, edge, pass_zero=mode)
        np.testing.assert_allclose(wave[var], expected[None, :], atol=2e-14)
    x = wave['x']
    np.testing.assert_allclose(wave['y'], signal.filtfilt([.3, .1], [2, -1.2, .3], x, padlen=6), atol=1e-13)
    expected = signal.filtfilt(wave['lp'][0], [1], np.column_stack((x.real.T, x.imag.T)), axis=0, padlen=36)
    np.testing.assert_allclose(wave['z'], expected, atol=1e-13)
    print("fir1 and filtfilt: 4 FIR designs, complex IIR and two-column FIR checked against SciPy")

# Compare the rotating-frame solver with an independent stationary-frame model.
with tempfile.TemporaryDirectory() as tmp:
    from scipy.integrate import solve_ivp
    def stationary(t, x):
        alpha, beta, omega, theta = x
        sn, cs = np.sin(2*theta), np.cos(2*theta)
        return [(6*np.sin(20*t)-alpha+.2*omega*sn)/.05,
                (-6*np.cos(20*t)-beta-.2*omega*cs)/.05,
                (.3*(-alpha*sn+beta*cs)-.01*omega)/.01, omega]
    grid = np.linspace(0, .5, 1001)
    sol = solve_ivp(stationary, (0, .5), np.zeros(4), t_eval=grid, atol=1e-13, rtol=1e-12)
    alpha, beta, speed, angle = sol.y
    iq = -alpha*np.sin(2*angle)+beta*np.cos(2*angle)
    src = (root/'examples/triphase.mdl').read_text(encoding='utf-8')
    path = Path(tmp)/'drive.mdl'
    for channel, expected in [('speed', speed), ('currentA', alpha), ('angle', angle), ('torque', .3*iq),
                              ('id', alpha*np.cos(2*angle)+beta*np.sin(2*angle)), ('iq', iq)]:
        path.write_text(src.replace('"speed"', '"'+channel+'"'), encoding='utf-8')
        result = json.loads(cli('simulate', path, '0.5', '0.0005'))
        np.testing.assert_allclose(result['traces'][0]['values'], expected, rtol=2e-8, atol=1e-8)
    print("PMSM: 6 channels at 1001 instants checked against stationary-frame SciPy integration")

with tempfile.TemporaryDirectory() as tmp:
    from scipy import ndimage
    folder = Path(tmp)
    script = folder/'pixels.m'
    script.write_text("""
I=mat2gray(A);
C=imfilter(I,H,'circular','conv');
D=imfilter(I,H,'replicate');
G=imgaussfilt(I,1.3);
M=medfilt2(I,[5 3],'symmetric');
N=imresize(I,[13 21],'nearest');
B=imresize(I,[26 34],'bilinear');
W=imbinarize(I,0.47);
""", encoding='utf-8')
    rng = np.random.default_rng(310)
    for k in range(5):
        a, h = rng.normal(size=(11,15)), rng.normal(size=(3,5))
        src, dst = folder/f'in{k}.mat', folder/f'out{k}.mat'
        io.savemat(src, {'A': a, 'H': h})
        cli('run', script, '--load', src, '--save', dst)
        got = io.loadmat(dst)
        pixels = (a-a.min())/np.ptp(a)
        for key, ref in [
            ('I', pixels), ('C', ndimage.convolve(pixels, h, mode='wrap')),
            ('D', ndimage.correlate(pixels, h, mode='nearest')),
            ('G', ndimage.gaussian_filter(pixels, 1.3, mode='nearest', radius=3)),
            ('M', ndimage.median_filter(pixels, (5,3), mode='reflect')),
            ('N', ndimage.zoom(pixels, (13/11,21/15), order=0, grid_mode=True, mode='nearest')),
            ('B', ndimage.zoom(pixels, (26/11,34/15), order=1, grid_mode=True, mode='nearest')),
            ('W', pixels>.47),
        ]:
            np.testing.assert_allclose(got[key], ref, atol=3e-14)
    print("40 grayscale operations checked against SciPy and NumPy")
