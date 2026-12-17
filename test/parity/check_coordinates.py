"""Verify angular units, quadrants, implicit expansion and spatial reconstruction."""
from pathlib import Path
import os
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

here = Path(__file__).resolve().parent
cli = Path(os.environ.get("MFV_CLI", here.parents[1] / "core/target/release/mfv-core"))
angles = np.array([[-720, -270, -180, -45, 0, 30, 90, 180, 360]])
tangent = np.tan(np.deg2rad([[-135, -45, -30, 0, 30, 45, 135]]))
ratios = np.array([[-1, -0.5, 0, 0.5, 1]])
across, up = np.array([[-3, -2, 0, 1]]), np.array([[-3], [0], [2]])
x, y = np.array([[3, 0, -4], [4, -3, 0]]), np.array([[4, 0, -3], [0, 4, 2]])
z = np.array([[1, 2, 3], [-2, 0, 4]])
vx, vy, vz = [np.array(a).reshape((2, 2, 2), order="F") for a in (
    [-1, 2, 0, 1, -2, 3, 0, 0], [4, 0, 0, 2, -1, -5, 0, 0], [0, 3, 2, -1, 1, 4, 0, -3])]
expected = {
    "sinDegrees": np.sin(np.deg2rad(angles)),
    "cosDegrees": np.cos(np.deg2rad(angles)),
    "radians": np.deg2rad(angles),
    "backDegrees": angles,
    "tanDegrees": tangent,
    "inverseTan": np.arctan(tangent),
    "inverseTanDegrees": np.rad2deg(np.arctan(tangent)),
    "inverseSin": np.arcsin(ratios),
    "inverseCos": np.arccos(ratios),
    "inverseSinDegrees": np.rad2deg(np.arcsin(ratios)),
    "inverseCosDegrees": np.rad2deg(np.arccos(ratios)),
    "quadrants": np.arctan2(up, across),
    "directions": np.rad2deg(np.arctan2(up, across)),
    "radii": np.hypot(across, up),
    "polarAngles": np.arctan2(y, x),
    "polarRadii": np.hypot(x, y),
    "polarHeights": z,
    "planeX": x,
    "planeY": y,
    "planeZ": z,
    "azimuths": np.arctan2(vy, vx),
    "elevations": np.arctan2(vz, np.hypot(vx, vy)),
    "distances": np.linalg.norm(np.stack((vx, vy, vz)), axis=0),
    "volumeX": vx,
    "volumeY": vy,
    "volumeZ": vz,
}
with tempfile.TemporaryDirectory() as tmp:
    dest = Path(tmp) / "coordinates.mat"
    subprocess.run([cli, "run", here / "coordinates.m", "--save", dest], check=True, timeout=30)
    actual = loadmat(dest)
    for key, values in expected.items():
        np.testing.assert_allclose(actual[key], values, rtol=1e-11, atol=1e-13, err_msg=key)
    print(f"{len(expected)} outputs, {sum(v.size for v in expected.values())} values checked")
