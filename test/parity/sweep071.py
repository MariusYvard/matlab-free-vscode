"""Independent, deterministic type/shape and boundary sweep. No external input."""
import json
from pathlib import Path
from sweep066 import cases as historical, shapes, unary, binary

HERE = Path(__file__).resolve().parent


def cases():
    for kind in ("int8", "uint8", "int16", "uint16", "int32", "uint32"):
        width = int(kind.split("int")[1])
        for shape, source in dict(shapes, bounds="[-Inf -257 -1 0 1 255 256 Inf NaN]",
                                  bits="[0 1 2 3 127 128 255 32768]").items():
            x = f"{kind}({source})"
            key = kind + ":" + shape
            for name in unary + ["bitcmp", "isnumeric", "isreal", "classUnderlying"]:
                yield name, key, f"{name}({x})"
            for name in binary + ["bitand", "bitor", "bitxor"]:
                for y, arg in [(f"{kind}(3)",kind+":scalar"),("2","double:scalar")]:
                    yield name,key+","+arg,f"{name}({x},{y})"
            for name, options in [
                ("bitshift",[-width-1,-width,-2,-1,0,1,2,width,width+1]),
                ("bitget",[0,1,width,width+1]),("bitset",[0,1,width,width+1,"2,0","2,1"])]:
                for option in options:
                    yield name,key+",option="+str(option),f"{name}({x},{option})"
    for shape, x in {"negative":"[-3 -2 -1 0 1]", "small":"[1e-14 1e-10 1e-6]",
                     "nonfinite":"[NaN Inf -Inf 0]", "large":"[1e8 1e10 1e12]",
                     "empty3":"zeros(2,0,3)","tall":"[1 2;3 4;5 6]"}.items():
        for name in unary:
            # Avoid factorial-sized allocations and expensive special-function orders.
            if name in ("factorial","compan","diag","vander","hankel","toeplitz") and shape=="large":
                continue
            yield name,"double:"+shape,f"{name}({x})"
    for kind in ("double","single"):
        for key,x in [("singular","[1 1;1 1]"),("dependent","[1 2;2 4]"),
                      ("ill","[1 1;1 1+1e-12]"),("tall","[1 2;2 4;3 6]"),("wide","[1 2 3;2 4 6]")]:
            for op in ("mldivide","mrdivide"):
                yield op,kind+":"+key+",self",f"{op}({kind}({x}),{kind}({x}))"


if __name__ == "__main__":
    excluded={x for _,_,x in historical()}
    rows={x:(name,key,x) for name,key,x in cases() if x not in excluded}
    (HERE/"sweep071.json").write_text(json.dumps(list(rows.values())))
    (HERE/"sweep071.txt").write_text("".join(x+"\n" for x in rows))
    print(len(rows), "new expressions")
