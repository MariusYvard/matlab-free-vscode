"""Momentum, energy and coupled speeds across a change in damping topology."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command, HERE, EXAMPLES


def solution(t):
    # x is relative displacement. The reduced mass is 2/3 kg.
    # x'' + 4.5 x' + 9 x = 0 after the coupling closes.
    edge = 0.375
    x0 = np.sin(3*edge)/3
    v0 = np.cos(3*edge)
    a = 2.25
    w = np.sqrt(9-a*a)
    r = np.maximum(0., t-edge)
    c = np.exp(-a*r)*np.cos(w*r)
    s = np.exp(-a*r)*np.sin(w*r)/w
    x = np.where(t < edge, np.sin(3*t)/3, x0*c+(v0+a*x0)*s)
    u = np.where(t < edge, np.cos(3*t), v0*c-(a*v0+9*x0)*s)
    va, vb = (2+u)/3, (2-2*u)/3
    kinetic = va*va+vb*vb/2
    potential = 3*x*x
    return np.column_stack((t, va, vb, kinetic, potential, 1-kinetic-potential,
                            np.zeros_like(t), np.zeros_like(t)))


def compare(cmd, refs, local):
    model = EXAMPLES/'mechanical073.mdl'
    result = json.loads(subprocess.check_output(
        [*cmd, 'simulate', model, '1', '0.001', '0', 'solver=stiff'], timeout=120))
    assert result['states'] == 3 and 'TR-BDF2' in result['method']
    traces = result['traces']
    assert [s['scope'] for s in traces] == ['SpeedA','SpeedB']+['Bilan de translation']*5
    actual = np.column_stack([result['time'], *[s['values'] for s in traces]])
    expected = solution(np.arange(1001)*0.001)
    np.testing.assert_allclose(actual, expected, rtol=0., atol=3e-6)
    np.testing.assert_allclose(2*actual[:,1]+actual[:,2], 2., rtol=0., atol=1e-10)
    assert np.all(np.diff(actual[:,5]) >= -1e-13)
    if not local:
        measured = loadmat(refs/'mfv_mechanical073.mat')['motion']
        np.testing.assert_allclose(measured[:,0], np.arange(20001)*5e-5, rtol=0., atol=1e-12)
        np.testing.assert_allclose(measured, solution(measured[:,0])[:,:3], rtol=0., atol=1e-4)
        np.testing.assert_allclose(actual[:,:3], measured[::20], rtol=0., atol=1e-4)
        print('max Simscape speed difference (m/s)', np.max(abs(actual[:,1:3]-measured[::20,1:])))
    print(model.name, actual.size, 'values, max absolute difference', np.max(abs(actual-expected)),
          'max energy residual', np.max(abs(actual[:,-1])), 'J')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--local', '--scipy', action='store_true')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.local)
