"""Generate the shared camera preview from the actual Rust implementation."""
from pathlib import Path
import json
import subprocess
import sys

here = Path(__file__).resolve().parent
chain = here.parents[1]
preset = json.loads((chain / "presets/spatial-canvas-v1.json").read_text())
specimen = json.loads((here / "specimen.json").read_text())
viewport = preset["viewport"]
projection = preset["projection"]
focus = preset["tuning"]["focus"]
plane_z = preset["canvas"]["planeZ"]
samples = [
    (f"route/{item['id']}", *item["sample"], plane_z)
    for item in specimen["routes"]
] + [
    (f"marker/{item['id']}", *item["at"], plane_z)
    for item in specimen["markers"]
]
stdin = "".join("\t".join(map(str, sample)) + "\n" for sample in samples)
result = {}
for view in preset["views"]:
    values = [
        view["projection"],viewport["width"],viewport["height"],viewport["devicePixelRatio"],
        *projection["target"], projection["distance"],projection["zoom"],
        projection["near"],projection["far"],view["pitchDegrees"],view["yawDegrees"],view["rollDegrees"],
        str(view["focusEnabled"]).lower(),*specimen["focusPoint"],focus["sharpHalfWidth"],focus["falloff"],focus["maxBlurPx"],plane_z,
    ]
    run = subprocess.run(
        ["cargo","run","--quiet","--offline","--locked","-p","lattice-chain-core",
         "--example","camera_specimen","--",*map(str,values)],
        cwd=chain,input=stdin,text=True,capture_output=True,check=True,
    )
    entries = {}
    for line in run.stdout.splitlines():
        key,*numbers = line.split("\t")
        x,y,depth,scale,blur,px,py = map(float,numbers)
        source = next(p for p in samples if p[0]==key)
        assert abs(px-source[1])<1e-6 and abs(py-source[2])<1e-6, (key,px,py,source)
        entries[key] = {"screen":[x,y],"depth":depth,"scale":scale,"blurPx":blur}
    assert len(entries)==len(samples)
    result[view["id"]] = entries
payload = json.dumps(result,indent=2) + "\n"
if "--check" in sys.argv:
    assert (here/"camera-fixture.json").read_text()==payload, "Camera fixture drift"
    print("Camera fixture matches Rust; all 36 plane-pick round trips passed.")
else:
    (here/"camera-fixture.json").write_text(payload)
    print("Wrote camera-fixture.json; all 36 plane-pick round trips passed.")
