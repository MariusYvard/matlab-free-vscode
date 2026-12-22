"""Check the shared native/WASM operation numbers before building the engines."""
from pathlib import Path
import ast
import json
import re

root = Path(__file__).resolve().parents[1]
registry = json.loads((root / "interop/operations.json").read_text(encoding="utf-8"))
core = (root / "extension/src/Core.ts").read_text(encoding="utf-8")
rust = (root / "core/src/lib.rs").read_text(encoding="utf-8")

# A static literal is deliberate. Do not execute extension code in this check.
literal = re.search(r"export const operations\s*=\s*(\[.*?\])\s*as const", core, re.S)
if not literal:
    raise SystemExit("Cannot find the static operation array in Core.ts")
ops = ast.literal_eval(literal[1])
if len(ops) != len(registry) or registry != {name: i for i, name in enumerate(ops)}:
    raise SystemExit("Unexpected wire ID in Core.ts. Preserve existing IDs and append new ones.")

# Inspect the top-level arms only. Nested discriminants are unrelated to the ABI.
body = rust.split("let reply = match op {", 1)[1].split("\n    };", 1)[0]
arms = re.findall(r"^        (\d+(?:\s*\|\s*\d+)*)\s*(?:if\b[^\n]*)?=>", body, re.M)
ids = {int(op) for arm in arms for op in arm.split("|")}
diff = ids.symmetric_difference(registry.values())
if diff:
    raise SystemExit(f"Unmatched Rust operation IDs in handle(): {sorted(diff)}")

pipe = (root / "core/src/bin/mfv-worker.rs").read_text(encoding="utf-8")
last = re.search(r"const LAST_OPERATION: u32 = (\d+);", pipe)
if not last or int(last[1]) != max(registry.values()):
    raise SystemExit("Native pipe does not accept the complete operation registry")
print(f"{len(ops)} native and WASM operation IDs verified")
