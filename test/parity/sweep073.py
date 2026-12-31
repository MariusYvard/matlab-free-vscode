"""Small deterministic inputs. Keep the three previous grids in their original order."""
import json
from pathlib import Path
from sweep066 import cases as historical
from sweep071 import cases as typed
from sweep072 import cases as boundaries

HERE = Path(__file__).resolve().parent


def vector(values, column):
    return "[" + (";" if column else " ").join(map(str, values)) + "]"


def cases():
    # Keep these probes first so an independent run can diagnose ordering,
    # conditioning and absolute errors without scanning the rest of the corpus.
    polynomials = [
        [2, -3, 1], [1, 0, 4], [3, -2, 5, 1], [1, -6, 11, -6],
        [3, 7, -1, 4, 6], [1, 1, 0, -1, -1], [5, -2, 1, -6, 9],
        [1, 3, 5, 7, 11, 13], [1, -1, 4, -5, 3, 1, 7],
        [1, -3, 1, 4, -2, 1, 4, -8], [1, 0, 1, 0, 2, 0, 4, 0, 1],
        [1, -4, 6, -4, 1], [1, 1024, 3, 1], [1, 7, 4, -6, 0, 0],
        [0, 0, 2, 1, -5, 0], [1, 4, -3, 0, 5, 2, 1, 7, 8, 2],
    ]
    for kind in ("double", "single"):
        for i, coeff in enumerate(polynomials):
            for col in (False, True):
                tag = f"{kind}:coeff{i}{'c' if col else 'r'}"
                a = f"{kind}({vector(coeff,col)})"
                for name in ("roots", "compan", "poly"):
                    yield name, tag, f"{name}({a})"
        for i, matrix in enumerate((
            "[1 2;3 6;5 10]", "[1 3 5;2 6 10]", "[1 -1;2 -2;4 -4;8 -8]",
            "[3 6 9;1 2 3;4 8 12]", "[0 0;1 0;0 2]", "[3 0;0 0]",
            "[1 1;1 1+1e-5]", "[1 1;1 1+1e-9]", "[1 1;1 1+1e-13]",
            "[1 0 0;0 1e-5 0;0 0 1e-10]", "[2 1;1 3;3 2;4 -1]",
            "[1 0;0 2;0 0;0 1e-20]", "[1 -3 2 7;2 1 4 -9]",
        )):
            x = f"{kind}({matrix})"
            for name in ("rank", "cond", "norm", "svd", "pinv"):
                yield name, f"{kind}:spectrum{i}", f"{name}({x})"
    # Alternating signs, noncentral peaks, zero samples and reversed order.
    for n in (5, 8, 9, 10, 13, 16, 17, 24, 31):
        samples = [(7*j+2) % 17 - 8 for j in range(n)]
        samples[n//2] = 0
        for amplitude in (17, 32767, 2147483647):
            values = [amplitude, *samples[1:-1], -amplitude]
            for col in (False, True):
                for kind in ("double", "single", "int32"):
                    a = f"{kind}({vector(values[::-1] if col else values,col)})"
                    key = f"{kind}:pulse{n}x{amplitude}{'c' if col else 'r'}"
                    yield "hilbert", key, f"hilbert({a})"
                    for lag in (1, n//2):
                        yield "xcorr", f"{key},option={lag}", f"xcorr({a},{lag})"
    # Independent, bounded vectors for the ordinary operating range.
    unary = """sum prod mean median range std var rms diff cumsum cumprod cummin
        cummax min max abs sign round ceil floor fix real imag conj angle isfinite
        isinf isnan any all nnz numel size length isrow iscolumn isvector
        flip fliplr flipud sort unique nonzeros tiedrank trace diag transpose
        double single uint8 int8 uint16 int16 uint32 int32""".split()
    for kind in ("double", "single", "int8", "uint8", "int16", "uint16", "int32", "uint32"):
        for n in (3, 4, 6, 7, 11, 15, 23):
            values = [(13*j+n) % 29 - 9 for j in range(n)]
            for col in (False, True):
                a = f"{kind}({vector(values,col)})"
                key = f"{kind}:series{n}{'c' if col else 'r'}"
                for name in unary:
                    yield name, key, f"{name}({a})"
                for name in ("plus", "minus", "times", "eq", "lt", "max", "min"):
                    yield name, f"{key},{kind}:scalar", f"{name}({a},{kind}(3))"


if __name__ == "__main__":
    prior = {x for source in (historical, typed, boundaries) for _, _, x in source()}
    rows = {x: (name, key, x) for name, key, x in cases() if x not in prior}
    (HERE/"sweep073.json").write_text(json.dumps(list(rows.values())))
    (HERE/"sweep073.txt").write_text("".join(x+"\n" for x in rows))
    print(len(rows), "new expressions")
