"""Offset sample hits, inherited phase and continuous relay with hidden crossings."""
import argparse
from pathlib import Path
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, HERE, EXAMPLES
from sim066 import run


def compare(cmd, refs, local):
    edges = np.arange(32)/16 + 1/96
    states = np.arange(32) % 2 == 0
    paths = [EXAMPLES/'sim073.mdl']
    if not local:
        dataset = loadmat(refs/'mfv_sim073.mat')
        paths.append(refs/'mfv_sim073.slx')
        measured = dataset['events']
        np.testing.assert_array_equal(measured[:, 1], states)
        np.testing.assert_allclose(measured[:, 0], edges, rtol=0., atol=1e-6)
        delayed, sampled, _, integral = dataset['raw'].ravel()
        for raw, y in [(sampled, [0.125,0.625,1.125,1.625]), (delayed, [0.,0.25,1.25,2.25])]:
            changes = raw[np.diff(raw[:, 1], prepend=0.) != 0]
            y = np.asarray(y)
            np.testing.assert_allclose(changes[:, 0], (np.arange(4)/2+0.125)[y!=0], rtol=0., atol=1e-10)
            np.testing.assert_allclose(changes[:, 1], y[y!=0], rtol=0., atol=1e-10)
        np.testing.assert_allclose(integral[-1, 1], 1., rtol=0., atol=2e-6)
    for path in paths:
        for step in (0.125, 0.015625):
            actual, report = run(cmd, path, '2', str(step), ['Delayed','Sampled','Contact','Integral'])
            t = np.arange(round(2/step)+1)*step
            hits = np.floor((t-0.125)/0.5)*0.5+0.125
            held = np.maximum(0., hits)
            lagged = 2*np.maximum(0., hits-0.5)
            elapsed = t[:, None]-edges[::2]
            charge = np.clip(elapsed, 0., 1/16).sum(axis=1)
            relay = ((elapsed >= 0.) & (elapsed < 1/16)).any(axis=1)
            np.testing.assert_allclose(actual, np.column_stack((t,lagged,held,relay,charge)), rtol=0.,atol=1e-11)
            events = report['relayEvents']
            instants = np.array([e['time'] for e in events])
            np.testing.assert_array_equal([e['active'] for e in events], states)
            np.testing.assert_allclose(instants, edges, rtol=0., atol=1e-12)
            if not local:
                np.testing.assert_allclose(instants, measured[:, 0], rtol=0., atol=1e-6)
                print(path.name, step, len(events), 'switches, max time error (s)', abs(instants-measured[:, 0]).max())
            else:
                print(path.name, step, len(events), 'switches vs analytic', abs(instants-edges).max())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', action='store_true')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.local)
