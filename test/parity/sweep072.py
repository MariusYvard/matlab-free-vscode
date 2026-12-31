"""Reproducible, bounded MATLAB probes for integer operations, empty axes and dynamic range."""
import json
from pathlib import Path
from sweep066 import cases as historical, unary
from sweep071 import cases as extension

HERE = Path(__file__).resolve().parent


def cases():
    # Include distinct shapes with the same elements and both signs of clipping.
    arrays = {
        "ties": "[0 3 3 5 5 9]",
        "reverse": "[9;5;5;3;3;0]",
        "mixed": "[-2 0 1 4;3 6 -4 1;7 5 2 0]",
        "columnPairs": "[0 0;3 4;6 8]",
        "rowPages": "reshape(1:12,1,3,4)",
        "pages": "reshape(-6:5,3,2,2)",
        "axes4": "reshape(0:15,2,2,2,2)",
        "clipped": "[-40000 -129 -30 0 127 129 256 65536]",
        "constant": "ones(3,3)",
        "rankOne": "[1 2 3;2 4 6;3 6 9]",
    }
    statistics = """trace iqr median range mean sum prod std var rms harmmean geomean
        max min cumsum cumprod cummin cummax trapz cumtrapz tiedrank unwrap cov zscore
        peak2peak rssq diff sort unique nonzeros nnz find flip fliplr flipud squeeze
        transpose ctranspose rot90 triu tril diag fftshift ifftshift numel length ndims
        size abs sign ceil fix floor round isreal ismatrix isvector isnumeric isinteger
        logical double single int8 uint8 int16 uint16 int32 uint32 isfinite isnan isinf
        all any not""".split()
    integers = ("int8","uint8","int16","uint16","int32","uint32")
    for kind in (*integers,"double","single"):
        for shape,source in arrays.items():
            x = f"{kind}({source})"
            key = f"{kind}:{shape}"
            for name in statistics:
                yield name,key,f"{name}({x})"
            for name in ("plus","minus","times","rdivide","ldivide","eq","lt","max","min","mod","rem"):
                for tag,scalar in ((kind+":scalar",kind+"(4)"),("double:scalar","4")):
                    yield name,key+","+tag,f"{name}({x},{scalar})"
            for name in ("poisspdf","poisscdf","pdist2","polyarea"):
                yield name,key+",double:scalar",f"{name}({x},1.5)"
            if shape in ("ties","reverse","clipped"):
                for name in ("poly","compan","roots","hankel","toeplitz","vander"):
                    yield name,key,f"{name}({x})"
                for order in (1,2,4):
                    yield "nchoosek",key+f",option={order}",f"nchoosek({x},{order})"
            if kind in integers:
                for name in ("bitand","bitxor","bitor"):
                    yield name,key+","+kind+":scalar",f"{name}({x},{kind}(15))"
                for name in ("bitget","bitset","bitshift"):
                    for bit in (1,4,8):
                        yield name,key+f",option={bit}",f"{name}({x},{bit})"
    # Only small volumes reach operations which may expand a zero-length axis.
    for form,dims in (("zeroLead","0,3,2"),("zeroTail","2,3,0"),("zeroFour","1,3,0,2"),
                      ("zeroTwice","0,0,2"),("zeroMiddle","3,0,2")):
        for kind in ("single","double"):
            for name in unary:
                x = f"zeros({dims},'{kind}')"
                yield name,f"{kind}:{form}",f"{name}({x})"
    for kind in ("single","double"):
        for shape,source in (("nonfiniteCol","[0;NaN;Inf;-Inf]"),
                             ("nonfiniteMix","[NaN 1;2 Inf;3 -Inf]"),
                             ("signs","[-5 -1 0 1 5]"),
                             ("poles","[0 -1 -2 -3 -4]")):
            for name in unary:
                yield name,f"{kind}:{shape}",f"{name}({kind}({source}))"
        for shape,x in (("small","[1e-14 1e-10 1e-6]"),("tiny","[1e-29;0]"),
                        ("dependent","[1 2;2 4;4 8]"),("ill","[1 0;0 1e-7;0 0]")):
            for name in ("norm","pinv","svd","rank","cond","detrend"):
                yield name,f"{kind}:{shape}",f"{name}({kind}({x}))"
    for magnitude in ("1e-200","1e-100","1e100","1e200"):
        a = f"({magnitude}+{magnitude}i)*eye(2)"
        for name,b in (("mldivide",f"[{magnitude};{magnitude}]"),("mrdivide",f"[{magnitude} {magnitude}]")):
            args = (a,b) if name=="mldivide" else (b,a)
            key = (f"complex:diag{magnitude},double:column" if name=="mldivide"
                   else f"double:row,complex:diag{magnitude}")
            yield name,key,f"{name}({','.join(args)})"


if __name__ == "__main__":
    excluded = {x for source in (historical,extension) for _,_,x in source()}
    rows = {x:(name,key,x) for name,key,x in cases() if x not in excluded}
    (HERE/"sweep072.json").write_text(json.dumps(list(rows.values())))
    (HERE/"sweep072.txt").write_text("".join(x+"\n" for x in rows))
    print(len(rows), "new expressions")
