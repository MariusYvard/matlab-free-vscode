from pathlib import Path
from subprocess import Popen, PIPE
from time import perf_counter_ns
from contextlib import ExitStack
from hashlib import sha256
from statistics import median, quantiles
import json, struct, sys, os, platform

def call(worker, op, payload):
    worker.stdin.write(struct.pack('<II', op, len(payload)) + payload)
    worker.stdin.flush()
    n, = struct.unpack('<i', worker.stdout.read(4))
    data = worker.stdout.read(abs(n))
    if n < 0:
        raise ValueError(data.decode())
    assert len(data) == n
    return data

with ExitStack() as stack:
    paths = [Path(p) / 'extension/out' / ('mfv-worker.exe' if os.name == 'nt' else 'mfv-worker') for p in sys.argv[1:]]
    assert len(paths) == 2
    workers = [stack.enter_context(Popen([path], stdin=PIPE, stdout=PIPE)) for path in paths]
    for worker in workers:
        assert worker.stdout.read(4) == b'MFV1'
    results = {'os':platform.system(),'machine':platform.machine(),'exe_sha256': [sha256(p.read_bytes()).hexdigest() for p in paths], 'cases': {}}
    keys = ['bands', 'drift', 'primefft', 'solve', 'varysvd', 'diffusion', 'oscillator051']
    if os.environ.get('MFV_COMPARE') in ('055', '056', '057', '058', '059', '060', '061', '062', '063', '064', '065'):
        keys.extend(json.loads(Path('test/perf/extra055.json').read_text(encoding='utf-8')))
    # Opt in to the long, isolated sensitivity test. Never filter the CI run.
    focus = os.environ.get('MFV_COLUMN_TRIAL') == '1' and not os.environ.get('CI')
    if focus:
        keys = ['bands', 'columns055']
    for key in keys:
        script = Path('test/perf', key + '.m').read_bytes()
        times = [[], []]
        digest = sha256()
        for i in range(1030 if focus else 330):
            source = f'pass={i+1};\n'.encode() + script
            outputs = [None, None]
            for j in ([1, 0] if i % 2 else [0, 1]):
                t = perf_counter_ns()
                call(workers[j], 0, source)
                dt = (perf_counter_ns() - t) / 1e6
                if i >= 30:
                    times[j].append(dt)
                outputs[j] = call(workers[j], 30, b'answer')
            if len(outputs[0]) <= 100 or outputs[0] != outputs[1]:
                a, b = outputs
                print(key, i, 'frame lengths', len(a), len(b), file=sys.stderr)
                if a[:80] == b[:80] and a[:4] == b'MFM1' and len(a) == len(b):
                    width = struct.unpack_from('<I', a, 12)[0] * 8
                    assert width in (8, 16)
                    pairs = []
                    for pos in range(80, len(a), width):
                        def value(frame):
                            return complex(*struct.unpack_from('<dd' if width == 16 else '<d', frame, pos))
                        x, y = value(a), value(b)
                        if not pairs and a[pos:pos+width] != b[pos:pos+width]:
                            print('first element (1-based)', 1+(pos-80)//width, x, y, file=sys.stderr)
                            pairs.append((0., 0.))
                        if pairs:
                            pairs.append((abs(x-y), abs(x-y)/max(abs(x), abs(y), sys.float_info.min)))
                    if pairs:
                        print('max abs, relative', *(max(column) for column in zip(*pairs)), file=sys.stderr)
                raise AssertionError((key, i))
            digest.update(outputs[0])
        results['cases'][key] = {
            'digest': digest.hexdigest(),
            'ms': [{'p50': median(t), 'p95': quantiles(t, n=100, method='inclusive')[94], 'raw': t} for t in times]
        }
print(json.dumps(results))
