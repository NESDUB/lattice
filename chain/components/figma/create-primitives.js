// Prepend geometry, manifest, variableIds and pageId from the foundation result.
// Intended for an inspected, empty Figma Design page. Do not replay over an existing library.
const page = await figma.getNodeByIdAsync(pageId);
if (!page || page.type !== "PAGE") throw new Error("Target page not found");
await figma.setCurrentPageAsync(page);
if (page.children.length) throw new Error("Target page is not empty");
page.name = "Primitive library";
const variables = {};
for (const [name,id] of Object.entries(variableIds)) {
  const variable = await figma.variables.getVariableByIdAsync(id);
  if (!variable) throw new Error("Missing variable " + name);
  variables[name] = variable;
}
const created = [];
const keep = n => (created.push(n.id), n);
const dims = manifest.geometryDefaults;
const defaults = manifest.shapeDefaults;
const [cx,cy] = defaults.center;
const line = (start,end) => "M "+start.join(" ")+" L "+end.join(" ");
if("backgrounds" in page){
  const hex=geometry.palette.canvas;
  page.backgrounds=[{type:"SOLID",color:{r:parseInt(hex.slice(1,3),16)/255,g:parseInt(hex.slice(3,5),16)/255,b:parseInt(hex.slice(5,7),16)/255}}];
}
const [W,H] = manifest.specimenFrame;
function paint(role) {
  const hex = geometry.palette[role];
  const color = {r:parseInt(hex.slice(1,3),16)/255,g:parseInt(hex.slice(3,5),16)/255,b:parseInt(hex.slice(5,7),16)/255};
  return figma.variables.setBoundVariableForPaint({type:"SOLID",color},"color",variables["color/"+role]);
}
function weight(n, token) {
  n.strokeWeight = dims[token];
  n.setBoundVariable("strokeWeight",variables["geometry/"+token]);
}
function shape(n,parent,name,x,y,w,h) {
  parent.appendChild(n); n.name=name; n.resize(w,h); n.x=x; n.y=y;
  return n;
}
function ellipse(parent,name,cx,cy,r,role,strokeToken,fill=null) {
  const n=shape(keep(figma.createEllipse()),parent,name,cx-r,cy-r,2*r,2*r);
  n.fills=fill?[paint(fill)]:[];
  n.strokes=strokeToken?[paint(role)]:[];
  if(strokeToken){n.strokeAlign="CENTER";weight(n,strokeToken);}
  return n;
}
function path(parent,name,d,role="route",token="route-stroke",planned=false) {
  const svg='<svg xmlns="http://www.w3.org/2000/svg" width="'+W+'" height="'+H+'" viewBox="0 0 '+W+' '+H+'"><path d="'+d+'" fill="none" stroke="'+geometry.palette[role]+'" stroke-width="'+dims[token]+'" stroke-linecap="round" stroke-linejoin="round"/></svg>';
  const n=keep(figma.createNodeFromSvg(svg));
  parent.appendChild(n);n.name=name;n.x=0;n.y=0;n.clipsContent=false;n.fills=[];
  const vectors=n.findAllWithCriteria({types:["VECTOR"]});
  if(vectors.length!==1)throw new Error("Expected a single vector for "+name);
  for(const v of vectors){
    created.push(v.id);v.name=name+" / centerline";v.fills=[];v.strokes=[paint(role)];
    v.strokeCap="ROUND";v.strokeJoin="ROUND";v.strokeAlign="CENTER";weight(v,token);
    if(planned)v.dashPattern=defaults.dashPattern;
  }
  return n;
}
function build(f,v) {
  const c=keep(figma.createComponent());c.name=v.name;c.resize(W,H);c.fills=[];c.clipsContent=false;
  c.description=f.purpose;
  if(f.id==="straight")path(c,"Centerline",geometry.paths.straight,"route","route-stroke",v.style==="planned");
  if(f.id==="fillet")path(c,"Fillet",geometry.paths[v.path],"route","route-stroke",v.style==="planned");
  if(f.id==="junction"){
    path(c,"Through",line(defaults.junctionThrough.start,defaults.junctionThrough.end));
    path(c,"Branch",geometry.paths[v.path]);
  }
  if(f.id==="ring"){
    ellipse(c,"Ring",cx,cy,defaults.ringRadius,v.role,"ring-stroke",v.filled?v.role:"canvas");
    if(v.centerDot)ellipse(c,"Center",cx,cy,defaults.activeDotRadius,v.role,null,v.role);
  }
  if(f.id==="capsule"){
    const n=shape(keep(figma.createRectangle()),c,"Enclosure",cx-defaults.capsuleWidth/2,cy-defaults.capsuleHeight/2,defaults.capsuleWidth,defaults.capsuleHeight);
    n.cornerRadius=dims["capsule-radius"];
    for(const key of ["topLeftRadius","topRightRadius","bottomLeftRadius","bottomRightRadius"])n.setBoundVariable(key,variables["geometry/capsule-radius"]);
    n.fills=[paint(v.filled?"route":"canvas")];n.strokes=[paint("route")];n.strokeAlign="CENTER";weight(n,"ring-stroke");
  }
  if(f.id==="pulse"){
    const halo=ellipse(c,"Outer envelope",cx,cy,defaults.pulseOuterRadius,v.role,"detail-stroke");
    halo.opacity=dims["pulse-opacity"];halo.setBoundVariable("opacity",variables["geometry/pulse-opacity"]);
    ellipse(c,"Inner envelope",cx,cy,defaults.pulseInnerRadius,v.role,"detail-stroke");
  }
  if(f.id==="anchor"){
    ellipse(c,"Point",cx,cy,defaults.anchorRadius,"focus","detail-stroke","canvas");
    const e=defaults.anchorGuideExtent,g=defaults.anchorGuideGap;
    path(c,"Guide",[
      line([cx-e,cy],[cx-g,cy]),line([cx+g,cy],[cx+e,cy]),
      line([cx,cy-e],[cx,cy-g]),line([cx,cy+g],[cx,cy+e])
    ].join(" "),"route","detail-stroke");
  }
  if(f.id==="progress"){
    path(c,"Track",geometry.paths.straight,"route","route-stroke");
    if(v.fraction>0){
      const {start,end}=defaults.straight;
      const stop=start.map((coord,i)=>coord+(end[i]-coord)*v.fraction);
      path(c,"Coverage",line(start,stop),"active","route-stroke");
    }
  }
  return c;
}
const result={};
let masterY=80;
for(const f of manifest.families){
  const variants=f.variants.map(v=>build(f,v));
  let owner;
  if(variants.length>1){
    owner=keep(figma.combineAsVariants(variants,page));owner.name=f.name;owner.description=f.purpose;
    variants.forEach((v,i)=>{v.x=20+i*(W+16);v.y=20;});
    owner.resize(40+variants.length*W+(variants.length-1)*16,H+40);
  }else{owner=variants[0];owner.name=f.name;}
  owner.x=1250;owner.y=masterY;masterY+=owner.height+68;
  result[f.id]={ownerId:owner.id,variants:variants.map((v,i)=>({id:v.id,name:f.variants[i].name,width:v.width,height:v.height}))};
}
return {createdNodeIds:created,mutatedNodeIds:[page.id],families:result};
