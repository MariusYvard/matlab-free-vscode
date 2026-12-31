"""Signal processing APIs absent in 0.72. Hold this corpus separate from the four grids."""
import json
from pathlib import Path

HERE = Path(__file__).parent


def cases():
    for length in (4, 8, 16, 32, 64):
        for x in (f"1:{length}", f"(1:{length})'", f"reshape(1:{2*length},{length},2)"):
            yield "bitrevorder", "binary", f"bitrevorder({x})"
    for radix in (2, 3, 4, 5, 6, 8, 10, 12, 16, 36):
        n = radix**2
        for x in (f"1:{n}", f"(1:{n})'", f"single(1:{n})", f"reshape(1:{2*n},{n},2)"):
            yield "digitrevorder", f"radix{radix}", f"digitrevorder({x},{radix})"
    for x in ("[0 0.1 1 10]", "[2;3;5]", "single([0.5 2 4])", "[1 2;3 4]", "1:30", "1e-8", "[2+3i 1-i]", "[-1 1]"):
        for option in ("", ",'voltage'", ",50", ",'voltage',75", ",'power'"):
            if option == ",'power'" and ("i " in x or "-" in x):
                continue
            yield "db", "measure", f"db({x}{option})"
    for x in ("1:17", "(1:22)'", "single(1:24)", "1:64", "[2 4 1 5 7 3 6 8]"):
        for n in (3, 4, 7, 8):
            for option in ("", ",0", ",1", ",2,'nodelay'", ",2,[1 2]", ",-1", ",-3,1"):
                yield "buffer", f"frame{n}", f"buffer({x},{n}{option})"
    for p,s in ((.08,.3),(.3,.08),(.2,.25),(.7,.5),(.1,.8),(.2,.4),(.45,.55),(.8,.3)):
        for ripple,atten in ((1,20),(3,60),(.1,40),(2,30)):
            yield "buttord", "digital", f"buttord({p},{s},{ripple},{atten})"
            yield "buttord", "analog", f"buttord({p},{s},{ripple},{atten},'s')"
    for b in ("1", "[1 2]", "[0 0 2]", "[1 2 3 4]"):
        for a in ("1", "[1 0 -0.5]", "[4 0 3 -1]"):
            yield "eqtflength", "numerator", f"eqtflength({b},{a})"
    # Beyond the old quadratic work budget, compare all signed lags.
    for n in (4096, 4250, 4800):
        for x in (f"ones(1,{n})", f"ones({n},1)/2", f"sin((1:{n})/128)/4"):
            yield "xcorr", "long", f"xcorr({x})"
            yield "xcorr", "long-coeff", f"xcorr({x},{n-1},'coeff')"
    # Text utilities. Compare every UTF-16 code unit, including padding.
    for expr in ("[1 2 3]", "pi", "0", "42", "-7", "single(1.25)", "int32(-7)",
                 "2.220446049250313e-16", "1.2345,3", "12345,3", "pi,'%.2f'",
                 "[1 2 3],'%02d'", "[0.5 2.5],'%.2f '", "[10 15 20],'%d,'"):
        yield "num2str", "text", f"double(num2str({expr}))"
    for expr in ("'%d:%d;', [1 2; 3 4]", "'%04d',[1 2]", "'%+06.2f%%',-1.25",
                 "'%5s:%-4s!','abc','x'", "'%.2e',0.001", "'%.3G',12345",
                 "'%g',1.5", "'%g',0.00001", "'%g,%g',[1.5 4]", "'%d x %d',3,4",
                 "'%s=%g','gain',2", "'%i',int32(-7)", "'%u',uint16(32)",
                 "'%d\\t%d\\n',[1 2;3 4]"):
        yield "sprintf", "text", f"double(sprintf({expr}))"


if __name__ == "__main__":
    rows = list(cases())
    assert len(set(row[2] for row in rows)) == len(rows)
    (HERE/"filters073.json").write_text(json.dumps(rows))
    (HERE/"filters073.txt").write_text("".join(row[2]+"\n" for row in rows))
    print(len(rows))
