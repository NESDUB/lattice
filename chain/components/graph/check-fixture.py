"""Check the audited Figma specimen against the renderer-neutral Rust geometry."""
import json
import math
from pathlib import Path
import subprocess

here = Path(__file__).resolve().parent
chain = here.parent.parent
primitive = json.loads((here.parent / "figma" / "primitives.json").read_text())
spec = json.loads((here / "graph-spec.json").read_text())
audit = json.loads((here / "figma-refs.json").read_text())["audit"]["combinedStation"]
g, s = primitive["geometryDefaults"], primitive["shapeDefaults"]
station = spec["station"]
center, label = station["anchors"]["center"], station["anchors"]["label"]
args = [
    s["ringRadius"], g["ring-stroke"], s["activeDotRadius"],
    s["pulseInnerRadius"], s["pulseOuterRadius"], g["detail-stroke"],
    g["pulse-opacity"], station["focusScale"],
    label[0] - center[0], label[1] - center[1],
]
output = subprocess.check_output(
    ["cargo", "run", "--quiet", "--locked", "--offline", "-p", "lattice-chain-core",
     "--example", "graph_fixture", "--", *map(str, args)],
    cwd=chain, text=True,
)
parts = {name: tuple(map(float, values)) for name, *values in
         (line.split("\t") for line in output.splitlines())}
names = ["Marker", "ActiveDot", "AttentionOuter", "AttentionInner", "FocusOuter", "FocusInner"]
measured = [e for shape in audit["shapes"] for e in shape["ellipses"]]
assert len(measured) == len(parts) == len(names)
for name, actual in zip(names, measured):
    diameter, stroke, opacity = parts[name]
    for value, key in [(diameter, "width"), (diameter, "height"), (opacity, "opacity")]:
        assert math.isclose(value, actual[key], abs_tol=1e-5), (name, key, value, actual[key])
    # The dot is fill-only; Figma reports a default strokeWeight even when absent.
    if name != "ActiveDot":
        assert math.isclose(stroke, actual["strokeWeight"], abs_tol=1e-5), (name, stroke)
assert audit["pausedVisible"]
print("PASS: 6 native Figma ellipses agree with the Rust geometry fixture")
