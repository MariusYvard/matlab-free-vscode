"""Two series heaters and a plate constrained to the same temperature."""
import argparse
from pathlib import Path
import tempfile

import numpy as np
from scipy.integrate import solve_ivp
from scipy.io import loadmat

from multirate057 import command, HERE, EXAMPLES
from sim066 import run


def analytic(voltage):
    # Independent one-dimensional reduction. Each heater stores 0.01 J/K.
    t = np.arange(1001)*5e-5

    def current(temp):
        return voltage/(3*(1 + 5e-5*(temp-298.15)))

    def rhs(_, temp):
        return (voltage*current(temp)-(temp-293.15))/.04

    out = solve_ivp(rhs, (0., t[-1]), [300.], t_eval=t, method='DOP853',
                    atol=1e-13, rtol=1e-13)
    assert out.success
    temp = out.y[0]
    return np.column_stack((t, temp, current(temp), temp-293.15))


def compare(cmd, refs, local, folder):
    model = EXAMPLES/'joule072.mdl' if local else refs/'mfv_joule072.slx'
    data = {} if local else loadmat(refs/'joule072.mat')
    for voltage, key in [(8, 'HOT072'), (2, 'COLD072')]:
        if voltage == 2:
            if local:
                original = model.read_text(encoding='utf8')
                model = folder/'joule072_cold.mdl'
                assert original.count('v0 "8"') == 1
                model.write_text(original.replace('v0 "8"', 'v0 "2"'), encoding='utf8')
            else:
                model = refs/'mfv_joule072_cold.slx'
        expected = analytic(voltage)
        if not local:
            np.testing.assert_allclose(data[key][::10], expected, atol=1e-5, rtol=0.)
            expected = data[key][::10]
        actual, result = run(cmd, model, '.05', '.00005', ['Temperature', 'Current', 'Loss'])
        assert result['states'] == 1
        np.testing.assert_allclose(actual[:, 0], expected[:, 0], atol=1e-12, rtol=0.)
        np.testing.assert_allclose(actual[:, 1:], expected[:, 1:], atol=1e-5, rtol=0.)
        t, temp, amps, flux = actual.T
        np.testing.assert_allclose(3*(1 + 5e-5*(temp-298.15))*amps, voltage, rtol=0., atol=1e-12)
        np.testing.assert_allclose(flux, temp-293.15, rtol=0., atol=1e-12)
        p = voltage*amps-flux
        residual = .04*(temp[1:]-temp[0])-np.cumsum(np.diff(t)*(p[:-1]+p[1:])/2)
        assert np.max(abs(residual)) < 1e-6
        print(model.name, actual.size, 'values, max abs', np.max(abs(actual-expected)),
              'max energy residual', np.max(abs(residual)), 'J')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--refs', type=Path, default=HERE)
    parser.add_argument('--scipy', action='store_true')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        compare(command(Path(folder)), args.refs, args.scipy, Path(folder))
