"""Reproduce exact Rust placement and path output using the shared JSON tuning."""
from pathlib import Path
import json
import subprocess

here = Path(__file__).resolve().parent
chain = here.parent.parent
p = json.loads((chain / "presets" / "spatial-layout-v1.json").read_text())
s = json.loads((here / "specimen.json").read_text())
primitives = json.loads((chain / "components" / "figma" / "primitives.json").read_text())
geometry = primitives["geometryDefaults"]
assert p["routeStroke"] == geometry["route-stroke"]
assert p["filletRadius"] == geometry["fillet-radius"]
f = p["footprint"]
args = [f[k] for k in ("left","right","top","bottom")] + [
    p[k] for k in ("lanePitch","rankPitch","clearance","routeStroke","filletRadius")]
expanded = s["nodes"] + s["addition"]["nodes"]
deps = s["dependencies"] + s["addition"]["dependencies"]
cases = [
    ("before",s["nodes"],s["dependencies"],None),
    ("expanded",expanded,deps,None),
    ("collapsed",expanded,deps,s["collapse"]),
    ("restored",expanded,deps,None),
]
lines = []
for name, nodes, edges, collapsed in cases:
    for n in nodes:
        lines.append("\t".join(["N",n["id"],n["parent"] or "-",str(n["order"]),str(int(n["id"]==collapsed)),str(int(n.get("parentPlanned",False)))]))
    for e in edges:
        lines.append("\t".join(["E",e["from"],e["to"],str(int(e["planned"]))]))
    lines.append("CASE\t"+name)
out = subprocess.check_output(["cargo","run","--quiet","--locked","--offline","-p","lattice-chain-core","--example","layout_fixture","--",*map(str,args)],cwd=chain,text=True,input="\n".join(lines)+"\n")
metadata = {n["id"]:n for n in expanded}
data = {"preset":p,"description":s["description"],"cases":{}}
for line in out.splitlines():
    kind,*v=line.split("\t")
    if kind=="CASE":
        case={"nodes":[],"routes":[]};data["cases"][v[0]]=case
    elif kind=="DELTA":
        case["delta"]=dict(zip(("added","removed","moved","unchanged","visibilityChanged"),map(int,v)))
    elif kind=="BOUNDS":
        case["bounds"]=list(map(float,v))
    elif kind=="NODE":
        name,rank,lane,x,y,visible,hidden=v
        case["nodes"].append({**metadata[name],"rank":int(rank),"lane":int(lane),"center":[float(x),float(y)],"visible":bool(int(visible)),"hiddenDescendants":int(hidden)})
    elif kind=="ROUTE":
        a,b,k,c,*nums,path=v
        case["routes"].append({"from":a,"to":b,"kind":k,"continuity":c,"bounds":list(map(float,nums[:4])),"length":float(nums[4]),"path":path})
    else:
        raise ValueError(line)
before,expanded,collapsed,restored=(data["cases"][k] for k in ("before","expanded","collapsed","restored"))
assert expanded["delta"]=={"added":2,"removed":0,"moved":0,"unchanged":8,"visibilityChanged":0}
assert collapsed["delta"]["moved"]==0 and collapsed["delta"]["visibilityChanged"]==1
assert restored["nodes"]==expanded["nodes"] and restored["routes"]==expanded["routes"]
assert restored["delta"]["moved"]==0
path=here/"layout-fixture.json"
path.write_text(json.dumps(data,indent=2)+"\n")
print(f"PASS: {len(before['nodes'])} existing nodes stayed fixed, 2 added, 1 hidden and restored; {len(expanded['routes'])} analytic routes")
