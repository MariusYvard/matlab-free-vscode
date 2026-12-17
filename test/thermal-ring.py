"""Validate a controlled thermal ring with both engines in the extracted native package."""

import json
import subprocess
import sys

import numpy as np
from scipy.sparse.linalg import expm_multiply

n = 8
capacity = 1.5 + np.arange(n) / 4.0
T = np.array([353.0, 293.0, 290.0, 287.0, 312.0, 295.0, 280.0, 293.0])
nodes = []
links = []


def block(label, x, y, kind, **props):
    blocktype = "Reference" if kind not in ("Scope", "SineWave") else kind
    if blocktype == "Reference":
        props.update(SourceType=kind)
    sid = len(nodes) + 1
    settings = "".join("      " + k + ' "' + str(v) + '"\n' for k, v in props.items())
    nodes.append(
        f'    Block {{\n      BlockType {blocktype}\n      Name "{label}"\n      SID "{sid}"\n      Position [{x}, {y}, {x + 108}, {y + 48}]\n{settings}    }}'
    )
    return str(sid)


def link(a, b, src="lconn:1", dst="lconn:1"):
    kind = "" if src.startswith("out") else '      LineType "Connection"\n'
    links.append(
        f'    Line {{\n{kind}      Src "{a}#{src}"\n      Dst "{b}#{dst}"\n    }}'
    )


taps = []
for i in range(n):
    x = 40 + 165 * i
    masses = [
        block(
            f"Corps {i + 1}{letter}",
            x,
            40 + 70 * j,
            "Thermal Mass",
            mass=capacity[i] * ratio,
            mass_unit="kg",
            sp_heat=1,
            sp_heat_unit="J/(kg*K)",
            T=T[i],
            T_unit="K",
        )
        for j, (letter, ratio) in enumerate([("A", 0.25), ("B", 0.75)])
    ]
    link(*masses)
    taps.append(masses[0])
L = np.zeros((n, n))
for k, (i, j) in enumerate(
    [(i, (i + 1) % n) for i in range(n)] + [(i, i + 4) for i in range(4)]
):
    r = 0.75 + 0.125 * k
    R = block(
        f"R{i + 1}-{j + 1}",
        120 + 165 * (k % n),
        195 + 80 * (k // n),
        "Thermal Resistance",
        R=r,
        R_unit="K/W",
    )
    link(taps[i], R)
    link(R, taps[j], "rconn:1")
    edge = np.eye(n)[i] - np.eye(n)[j]
    L += np.outer(edge, edge) / r
ref = block("Origine", 1120, 275, "Thermal Reference")
scope = block("Temperatures", 600, 580, "Scope", NumInputPorts=n)
for i in range(n):
    x = 40 + 165 * i
    sensor = block(f"Sonde {i + 1}", x, 360, "Temperature Sensor")
    converter = block(f"K {i + 1}", x, 450, "PS-Simulink Converter", Unit="K")
    link(taps[i], sensor)
    link(sensor, ref, "rconn:2")
    link(sensor, converter, "rconn:1")
    link(converter, scope, "out:1", "in:" + str(i + 1))
flow = block("Flux commande", 40, 640, "Controlled Heat Flow Rate Source")
convert = block("Commande W", 235, 640, "Simulink-PS Converter", Unit="W")
sine = block("Variation 8 W", 440, 640, "SineWave", Amplitude=8, Frequency=3)
link(taps[0], flow)
link(flow, ref, "rconn:2")
link(sine, convert, "out:1", "in:1")
link(convert, flow, "rconn:1", "rconn:1")
model = (
    'Model {\n  Name "Anneau commande"\n  System {\n'
    + "\n".join(nodes + links)
    + "\n  }\n}\n"
)
runner = """
const {session}=require('./test/perf/worker.cjs')
const file = process.argv[1]
const mdl = require('node:fs').readFileSync(0)
;(async()=>{
 const data={}
 for(const wasm of [true,false]){
  const mode=wasm?'wasm':'native'
  await session(file,async call=>{
    const model=(await call('diagram',mdl)).systems[0]
    const results=[]
    for(const step of [.004,.002,.001]){
      const res=await call('simulate',JSON.stringify([{...model,solver:'stiff'},1,step,0]))
      if(res.states!==8)throw Error('wrong state count '+res.states)
      results.push(res.traces.map(t=>t.values))
    }
    data[mode]=results
    if((await call('runtime')).engine!==mode)throw Error('wrong engine')
  },{wasm})
 }
 console.log(JSON.stringify(data))
})().catch(err=>{console.error(err);process.exitCode=1})
"""
result = subprocess.run(
    ["node", "-e", runner, sys.argv[1]],
    input=model,
    text=True,
    check=True,
    stdout=subprocess.PIPE,
)
outputs = json.loads(result.stdout)
# Add sin(3t) and cos(3t) to turn the forced system into a linear homogeneous ODE.
M = np.zeros((10, 10))
M[:8, :8] = -L / capacity[:, None]
M[0, 8] = -8 / capacity[0]
M[8, 9], M[9, 8] = 3, -3
reference = expm_multiply(M, np.r_[T, 0.0, 1.0], start=0.0, stop=1.0, num=1001)[:, :8]
energy = T @ capacity + 8 / 3 * (np.cos(3 * np.arange(1001) / 1000) - 1)
assert np.max(np.abs(reference @ capacity - energy)) < 1e-10
stats = {}
for mode, results in outputs.items():
    info = []
    for stride, data in zip((4, 2, 1), results, strict=True):
        temperature = np.array(data).T
        assert temperature.shape == reference[::stride].shape
        err = float(np.max(np.abs(temperature - reference[::stride])))
        drift = float(np.max(np.abs(temperature @ capacity - energy[::stride])))
        assert err < 3.0e-6 * stride * stride and drift < 2.5e-6 * stride * stride, (
            mode,
            err,
            drift,
        )
        info.append(
            dict(
                step=stride * 0.001,
                values=temperature.size,
                maxKelvin=err,
                maxJoule=drift,
            )
        )
    assert all(
        3.9 < a["maxKelvin"] / b["maxKelvin"] < 4.1 for a, b in zip(info, info[1:])
    )
    stats[mode] = info
print("Thermal ring", json.dumps(stats))
