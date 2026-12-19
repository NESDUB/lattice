"""Compare the recorded native design readback with the current Rust fixture."""
import json
from pathlib import Path
p = Path(__file__).resolve().parent
fixture = json.loads((p / "layout-fixture.json").read_text())
audit = json.loads((p / "figma-refs.json").read_text())
for name, case in audit["cases"].items():
    source = fixture["cases"][name]
    nodes = {n["id"]: n["center"] for n in source["nodes"] if n["visible"]}
    routes = {(r["from"], r["to"]): r["bounds"] for r in source["routes"]}
    assert {n["modelId"]: n["center"] for n in case["stationAudit"]} == nodes
    assert {(r["from"], r["to"]): r["actual"] for r in case["routeAudit"]} == routes
    assert case["images"] == 0 and case["textFonts"] == ["Inter"]
    assert all(n["masterId"] == "22:57" for n in case["stationAudit"])
    print(name, len(nodes), "stations;", len(routes), "routes: exact recorded coordinates and bounds")
