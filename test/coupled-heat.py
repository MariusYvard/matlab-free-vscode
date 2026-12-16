# Usage: python test/coupled-heat.py output-of-checks.json
import json
import sys
import numpy as np
from scipy.integrate import solve_ivp

def ode(t, state):
    temp = state[0]
    power = 270 * (1 + 0.0015 * (temp - 400))
    loss = 2 * (temp - 300) + 4e-9 * (temp**4 - 300**4)
    return [(power - loss) / 100, power, loss]

data = json.load(open(sys.argv[1], encoding='utf-8'))
ref = solve_ivp(ode, (0, 600), (300., 0., 0.), method='DOP853',
                t_eval=np.linspace(0,600,1201), rtol=2e-13, atol=1e-12)
assert ref.success
temp, energy_in, energy_out = ref.y
zeros = np.zeros_like(temp)
expected = np.array([temp-273.15, 270*(1+.0015*(temp-400)), zeros,
    2*(temp-300), 4e-9*(temp**4-300**4), energy_in, energy_out, 100*(temp-300), zeros])
for mode in ('wasm','native'):
    actual = np.asarray(data[mode]['traces'])
    assert actual.shape == expected.shape and np.isfinite(actual).all()
    errors = abs(actual-expected).max(axis=1)
    print(mode, json.dumps(dict(count=actual.size, maxAbs=errors.tolist())))
    assert np.all(errors < [.002,.001,1e-12,.004,.003,.5,1.,.2,1.])
