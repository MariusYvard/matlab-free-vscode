"""Build the offline report from the extracted MATLAB and paired CI artifacts."""
import json
import sys
from pathlib import Path

root = Path(__file__).parent
refs = Path(sys.argv[1])


def read(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


timing = read(refs / "test/perf/timings.json")
validation = {}
for name in ["comparison", "worker", "native-worker", "auto-worker"]:
    results = read(refs / f"{name}.json")
    assert len(results) == 354 and all(r["passed"] for r in results.values())
    assert sum(r["count"] for r in results.values()) == 89289
    validation[name] = results
assert sum(case["count"] for case in timing["cases"].values()) == 149800
campaigns = []
for arg in sys.argv[2:]:
    run, folder = arg.split("=", 1)
    path = Path(folder)
    cpu = next(s.split(":", 1)[1].strip() for s in (path/"cpu.txt").read_text().splitlines()
               if s.startswith("Model name:"))
    campaign = dict(run=run, cpu=cpu, checksums=(path/"checksums.txt").read_text().splitlines())
    for mode in ["wasm", "native"]:
        data = read(path/f"{mode}.json")
        assert len(data["cases"]) == 28
        for case in data["cases"].values():
            assert all(len(case[k]["raw"]) == 31 and min(case[k]["raw"]) > 0 for k in ("old","current"))
        assert (path/f"old-{mode}.sha").read_bytes() == (path/f"new-{mode}.sha").read_bytes()
        data["rssKiB"] = [int((path/f"{version}-{mode}.rss").read_text()) for version in ["old","new"]]
        campaign[mode] = data
    assert campaign['native']['previous'] == campaign['wasm']['previous']
    direct = read(path/'fft.json')
    assert len(direct["study"]) == 6
    cases = {}
    for key, case in direct['study'].items():
        stats = []
        for raw in case['raw']:
            assert len(raw) == 40 and min(raw) > 0
            values = sorted(raw)
            stats.append(dict(raw=raw, p50=(values[19]+values[20])/2,
                              p95=values[37]*0.95+values[38]*0.05))
        cases[key] = dict(old=stats[0], current=stats[1], speedup=case['speedup'])
    campaign["fft"] = dict(cases=cases, node=direct["node"], samples=direct["samples"])
    handoff = read(path/"handoff.json")
    assert handoff["samples"] == 101 and handoff["warmups"] == 12
    assert set(handoff["cases"]) == {"1","3","8","16"}
    for series in handoff["cases"].values():
        for phase in ("total","matrix","next"):
            assert len(series[phase]) == 2
            for stats in series[phase]:
                raw = sorted(stats["raw"])
                assert len(raw) == 101 and min(raw) > 0
                assert (raw[50], raw[95]) == (stats["p50"], stats["p95"])
    campaign["handoff"] = handoff["cases"]
    campaign["cache"] = {}
    campaign["spectrum"] = {}
    for mode in ("native", "wasm"):
        spectra = read(path/f"spectrum-{mode}.json")
        assert spectra["engine"] == mode and spectra["n"] == 64
        assert set(spectra["cases"]) == {"8", "32", "64"}
        for pair in spectra["cases"].values():
            assert len(pair) == 2
            for stats in pair:
                raw = sorted(stats["raw"])
                assert len(raw) == 101 and min(raw) > 0 and 0 <= stats["maxAbs"] < 1e-11
                assert raw[50] == stats["p50"] and raw[95] == stats["p95"]
        campaign["spectrum"][mode] = spectra["cases"]
        data = read(path/f"cache-{mode}.json")
        assert data["engine"] == mode and len(data["cases"]) == 8
        for case in data["cases"].values():
            assert case["checks"] and all(len(case[k]["raw"]) == 200 and min(case[k]["raw"]) > 0
                                         for k in ("old", "current"))
        campaign["cache"][mode] = data
    rk = [json.loads(line) for line in (path/"rk4.jsonl").read_text().splitlines()]
    assert len(rk) == 6 and all(len(row["stats"]) == 2 for row in rk)
    assert all(len(s["raw"]) == 51 and min(s["raw"]) > 0 for row in rk for s in row["stats"])
    stiff = [json.loads(line) for line in (path/"stiff.jsonl").read_text().splitlines()]
    assert len(stiff) == 3 and all(row['solver'] == 'stiff' and len(row['stats']) == 2 for row in stiff)
    for row in stiff:
        assert all(len(s['raw']) == 51 and min(s['raw']) > 0 for s in row['stats'])
        assert len(row['errors']) == 2 and max(row['errors']) < row['tolerance']
    campaign["rk4"] = rk
    campaign["stiff"] = stiff
    campaign["forced"] = [json.loads(line) for line in (path/"forced.jsonl").read_text().splitlines()]
    campaign["forced"].extend(json.loads(line) for line in (path/"nonlinear.jsonl").read_text().splitlines())
    assert len(campaign["forced"]) == 4
    for row in campaign["forced"]:
        assert len(row["stats"]) == 2 and all(len(s["raw"]) == 51 for s in row["stats"])
        assert all(error < limit for trial in row["errors"] for error, limit in zip(trial, row["tolerances"], strict=True))
    campaign["small"] = {}
    for mode in ("native", "wasm"):
        short = read(path/f"small-{mode}.json")
        assert set(short) == {"1", "3", "16", "32"}
        for pair in short.values():
            assert len(pair) == 2
            for entry in pair:
                seq = sorted(entry["raw"])
                assert len(seq) == 301 and entry["p50"] == seq[150] and entry["p95"] == seq[285]
        campaign["small"][mode] = short
    assert all(0 <= row["maxError"] < 1e-7 for row in rk)
    figures = read(path / "figures.json")
    assert set(figures["results"]) == {"dense","moving","cloud","surface"}
    for scene in figures["results"].values():
        for phase in ("total","decode"):
            assert len(scene[phase]) == 2
            for record in scene[phase]:
                values = sorted(record["raw"])
                assert len(values) == 101 and min(values) >= 0
                assert record["p50"] == values[50] and record["p95"] == values[95]
    campaign["figures"] = figures
    campaigns.append(campaign)
assert all(p["native"]["previous"] == "0.44.0" for p in campaigns)
assert len(campaigns) == 5 and len(timing["cases"]) == 16
webview = read(refs / "webview.json")
for record in webview.values():
    assert record["version"] == webview["portable"]["version"]
    rotation = record["rotation"]
    assert rotation["version"] == record["version"]
    for scene in ["space", "surface"]:
        pair = rotation[scene]
        assert pair["old"]["css"] == pair["current"]["css"]
        for run in pair.values():
            values = sorted(run["raw"])
            assert len(values) == 31 and min(values) > 0
            assert run["p50"] == values[15] and abs(run["p95"]-(values[28]+values[29])/2) < 1e-8
    assert record["unit"] == "ms" and record["bytes"] == 320144
    assert record["figures"]["curve"]["bytes"] == 8192 * 16
    assert record["figures"]["space"]["bytes"] == 8192 * 24
    for series in (record, record["figures"]["curve"], record["figures"]["space"]):
        series["stats"] = {}
        for kind in ("arrays", "binary"):
            values = sorted(series["samples"][kind])
            assert len(values) == 31 and min(values) > 0
            series["stats"][kind] = dict(p50=values[15], p95=(values[28]+values[29])/2)
render = [read(refs/f"render-{tag}.json") for tag in ("old", "new")]
assert render[0]["browser"] == render[1]["browser"]
assert render[0]["viewport"] == render[1]["viewport"]
for data in render:
    assert len(data["samples"]) == 4 and min(data[k+"Pixels"] for k in ("space","mixed","surface")) > 1000
    data["stats"] = {}
    for name, samples in data["samples"].items():
        data["stats"][name] = {}
        for key in ("sync","twoFrames"):
            values = sorted(item[key] for item in samples)
            assert len(values) == 31 and min(values) >= 0
            data["stats"][name][key] = dict(p50=values[15],p95=(values[28]+values[29])/2)
zoom = read(refs/'zoom.json')
assert set(zoom['scenes']) == {'plot3', 'scatter3', 'mesh', 'surf'}
for case in zoom['scenes'].values():
    assert len(case['samples']) == 2
    case['stats'] = []
    for sample in case['samples']:
        values = sorted(sample)
        assert len(values) == 31 and min(values) >= 0
        case['stats'].append(dict(p50=values[15], p95=(values[28]+values[29])/2))
formatting = read(refs/'format.json')
for case in formatting['cases'].values():
    values = sorted(case['raw'])
    assert len(values) == 31 and min(values) >= 0
    assert case['p50'] == values[15] and abs(case['p95']-(values[28]+values[29])/2) < 1e-8
gpu = read(refs/'gpu.json')
assert set(gpu['scenes']) == {'8192', '32768'}
for scene in [*gpu['scenes'].values(), *gpu['grids'].values()]:
    for method in ('canvas','webgl'):
        stats = scene[method]['readback']
        raw = sorted(stats['raw'])
        assert len(raw) == 31 and min(raw) > 0 and stats['p50'] == raw[15]
        assert abs(stats['p95'] - (raw[28]+raw[29])/2) < 1e-8
hardware = read(refs/'hardware.json')
previous_gpu = read(refs/'hardware-044.json')
assert hardware['renderer'] == previous_gpu['renderer']
for section in ('scenes', 'grids'):
    for key, scene in hardware[section].items():
        old = previous_gpu[section][key]['upload']
        new = scene['upload']
        assert new['calls'] == 2 and new['palette'] == 1024
        assert new['geometry'] + new['palette'] <= old['geometry'] + old['palette']
        scene['previousUpload'] = old
        previous = previous_gpu[section][key]
        scene['previousRotation'] = previous['webgl']['readback']
        if section == "scenes":
            scene['previousProbe'] = previous['probe']
            for stats in [previous['probe'],scene['probe']]:
                raw = sorted(stats['raw'])
                assert len(raw) == 31 and min(raw) > 0 and raw[15] == stats['p50']
                assert abs(stats['p95'] - (raw[28]+raw[29])/2) < 1e-8
assert 'swiftshader' not in hardware['renderer'].lower()
assert set(hardware['scenes']) == set(gpu['scenes'])
assert set(hardware['grids']) == {'mesh', 'surf'}
for scene in [*hardware['scenes'].values(), *hardware['grids'].values()]:
    for method in ('canvas','webgl'):
        stats = scene[method]['readback']
        raw = sorted(stats['raw'])
        assert len(raw) == 31 and min(raw) > 0 and stats['p50'] == raw[15]
        assert abs(stats['p95'] - (raw[28]+raw[29])/2) < 1e-8
report = dict(hardware=hardware, gpu=gpu, zoom=zoom, formatting=formatting, webview=webview, render=render, version="0.45.0", reference=int((refs/"reference.txt").read_text(encoding="utf-8-sig").strip()), linux=timing, parity=validation, pairs=campaigns)
encoded = json.dumps(report, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
(root/"benchmark-0.45.0.json").write_text(json.dumps(report, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
template = (root/"report-045.template.html").read_text(encoding="utf-8")
(root/"performances-0.45.0.html").write_text(template.replace("REFERENCE_ID",str(report["reference"])).replace("<!--DATA-->",encoded.replace("<",r"\u003c")), encoding="utf-8")
