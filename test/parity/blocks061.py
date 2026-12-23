"""Replay overlapping assignments in column-major order against NumPy."""
from pathlib import Path
import random
import subprocess
import tempfile

import numpy as np
from scipy.io import loadmat

from multirate057 import command


SEED = 610061
SHAPES = [(18, 21), (9, 10, 7), (8, 11, 5, 4), (1, 8, 9, 2, 3)]


def cases():
    rng = random.Random(SEED)
    script, expected = [], {}
    for i, shape in enumerate(SHAPES):
        name = f"A{i}"
        array = np.zeros(shape)
        script.append(f"{name}=zeros({','.join(map(str, shape))});")
        for step in range(75):
            axes, selection = [], []
            for size in shape:
                if rng.random() < 0.45:
                    axes.append(":")
                    selection.append(list(range(size)))
                else:
                    n = rng.randint(1, min(size, 4))
                    indices = [rng.randrange(size) for _ in range(n)]
                    axes.append("[" + " ".join(str(x+1) for x in indices) + "]")
                    selection.append(indices)
            dims = tuple(map(len, selection))
            total = int(np.prod(dims))
            if rng.random() < 0.6:
                items = np.arange(1, total+1)
                text = f"reshape(1:{total},{','.join(map(str, dims))})"
            else:
                items = np.full(total, step)
                text = str(step)
            script.append(f"{name}({','.join(axes)})={text};")
            # Advanced indexing with duplicate destinations would make the
            # winning value ambiguous. Write in MATLAB order explicitly.
            for j, value in enumerate(items):
                position = np.unravel_index(j, dims, order="F")
                address = tuple(axis[k] for axis, k in zip(selection, position, strict=True))
                array[address] = value
        expected[name] = array
    return "\n".join(script), expected


def main():
    script, expected = cases()
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        source, dest = tmp / "blocks.m", tmp / "observed.mat"
        source.write_text(script, encoding="utf-8")
        subprocess.check_output([*command(tmp), "run", source, "--save", dest], timeout=30)
        observed = loadmat(dest)
        for name, array in expected.items():
            np.testing.assert_array_equal(observed[name], array, err_msg=name)
    size = sum(a.size for a in expected.values())
    print(f"Seed {SEED}, {75*len(SHAPES)} assignments at ranks 2 to 5, {size} final values")


if __name__ == "__main__":
    main()
