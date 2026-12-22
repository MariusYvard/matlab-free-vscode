"""Compare the electrothermal solver to actual Simscape Foundation sensor traces."""
from pathlib import Path
import argparse
import json
import subprocess
import tempfile

import numpy as np
from scipy.integrate import cumulative_trapezoid, solve_ivp
from scipy.io import loadmat

from multirate057 import command, EXAMPLES, HERE

LABELS = ('time_s', 'temperature_K', 'power_W', 'loss_W', 'work_J',
          'lost_J', 'stored_J', 'residual_J')
ATOL = (1e-12, 1e-4, 5e-6, 1e-4, 3e-6, 3e-6, 3e-6, 3e-6)
FINE = np.arange(10001)*5e-6


def scipy_reference(volts):
    """Optional offline check of the circuit equations via high-order explicit RK."""
    def rate(_, state):
        temp = state[0]
        resistance = 1. + 5e-5*(temp - 298.15)
        return [(volts**2/resistance - (temp - 293.15))/.01]

    result = solve_ivp(rate, (0., .05), [300.], t_eval=FINE,
                       method='DOP853', atol=1e-13, rtol=1e-13)
    if not result.success:
        raise RuntimeError(result.message)
    temp = result.y[0]
    return np.column_stack((result.t, temp, volts/(1. + 5e-5*(temp-298.15)), temp-293.15))


def reference(sensors, volts):
    if sensors.shape != (10001, 4) or not np.isfinite(sensors).all():
        raise ValueError(f'Invalid sensor record for {volts} V')
    t, temp, amps, loss = sensors.T
    np.testing.assert_allclose(t, FINE, rtol=0., atol=ATOL[0])
    # Compute electrical work and external heat from independent probes at
    # 5 us. Only after integration do we select the coarser 50 us output grid.
    power = volts*amps
    work = cumulative_trapezoid(power, t, initial=0.)
    lost = cumulative_trapezoid(loss, t, initial=0.)
    stored = .01*(temp-300.)
    residual = stored + lost - work
    if np.max(np.abs(residual)) > 1e-6 or (stored[-1] > 0) != (volts == 8):
        raise ValueError(f'Inconsistent reference energy for {volts} V')
    return np.column_stack((t, temp, power, loss, work, lost, stored, residual))[::10]


def observe(cmd, folder, volts):
    source = EXAMPLES / 'joule060.mdl'
    if volts == 2:
        text = source.read_text(encoding='utf-8')
        if text.count('v0 "8"') != 1:
            raise ValueError('Expected one 8 V source')
        source = folder / 'cooling.mdl'
        source.write_text(text.replace('v0 "8"', 'v0 "2"'), encoding='utf-8')
    result = json.loads(subprocess.check_output(
        [*cmd, 'simulate', source, '0.05', '0.00005'], timeout=60))
    traces = result['traces']
    if (len(traces) != 9 or not traces[0]['source'].endswith('(K)')
            or any(trace['scope'] != 'Bilan électrothermique' or trace['port'] != i
                   for i, trace in enumerate(traces[1:], 1))):
        raise ValueError('Missing temperature or energy balance')
    # No convection or radiation paths are present.
    for i in [3, 4]:
        np.testing.assert_array_equal(traces[i]['values'], np.zeros(1001))
    return np.column_stack([result['time']] + [traces[i]['values'] for i in [0, 1, 2, 5, 6, 7, 8]])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--scipy', action='store_true', help='Use a local ODE instead of Simscape')
    parser.add_argument('--mat', type=Path, default=HERE / 'joule060.mat')
    args = parser.parse_args()
    print('Local SciPy DOP853 only' if args.scipy else f'Simscape Foundation: {args.mat}')
    data = None if args.scipy else loadmat(args.mat)
    count = 0
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        cmd = command(tmp)
        for key, volts in [('HOT060', 8), ('COLD060', 2)]:
            sensors = scipy_reference(volts) if args.scipy else data[key]
            expected = reference(sensors, volts)
            actual = observe(cmd, tmp, volts)
            if actual.shape != expected.shape or not np.isfinite(actual).all():
                raise ValueError(f'{key}: expected {expected.shape}, got {actual.shape} or nonfinite')
            for i, (name, atol) in enumerate(zip(LABELS, ATOL, strict=True)):
                diff = np.abs(actual[:, i]-expected[:, i])
                print(f'{key} {name} max absolute error {diff.max():.6g}, tolerance {atol:g}')
                np.testing.assert_allclose(actual[:, i], expected[:, i], rtol=0., atol=atol,
                                           err_msg=f'{key} {name}')
            count += actual.size
    print(f'Electrothermal: 2 arrays, {count} compared values')


if __name__ == '__main__':
    main()
