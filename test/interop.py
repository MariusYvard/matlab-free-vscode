"""Independent, offline interop tests. Run after cargo build --release."""
from pathlib import Path
import json
import subprocess
import tempfile
import zipfile
import numpy as np
import h5py
from scipy import io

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
    assert {k for k, e in info.items() if e['loaded']} == {'I', 'L'}
    assert info['C']['complex'] and info['S']['class'] == 'struct'
    assert info['I']['preview'] == '3\t-9\n'
    book = folder / 'exemple.mlx'
    with zipfile.ZipFile(book, 'w', compression=zipfile.ZIP_DEFLATED) as z:
        z.writestr('matlab/document.xml', """
<w:document xmlns:w="urn:test"><w:p><w:r><w:t>ignore()</w:t></w:r></w:p>
<w:p><w:pPr><w:pStyle w:val="code"/></w:pPr><w:r><w:t><![CDATA[A=1;]]></w:t>
<w:t>disp(A&lt;2)</w:t></w:r></w:p></w:document>""")
        z.writestr('matlab/output.xml', 'ignore()')
    assert cli('extract', book) == 'A=1;disp(A<2)\n'
    with h5py.File(src, 'w', userblock_size=512) as h:
        ds = h.create_dataset('A', data=a.T, compression='gzip')
        ds.attrs['MATLAB_class'] = np.bytes_('double')
    with src.open('r+b') as out:
        out.write(b'MATLAB 7.3 MAT-file'.ljust(124) + b'\\0\\x02IM')
    script.write_text('disp(A(2,1))')
    assert float(cli('run', script, '--load', src)) == a[1, 0]
    print('168 NumPy comparisons, mixed types, overwrite protection, MLX OK')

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
                    np.testing.assert_array_equal(got[key], expected[key])
print(f'{opened}/{len(files)} MAT inspected, {imported} round-tripped, modern v7.3 import checked separately')
