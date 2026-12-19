// Prepend fixture, primitiveSpec, primitiveRefs, geometry, graphSpec, graphRefs,
// spatialPreset and caseName. For first execution omit studyPageId; later reuse
// the returned page ID. One case per call; do not duplicate an existing case.
const existingPage = typeof studyPageId === "undefined" ? null : await figma.getNodeByIdAsync(studyPageId);
if (typeof studyPageId !== "undefined" && existingPage?.type !== "PAGE") throw new Error("Missing study page");
const page = existingPage || figma.createPage();
await figma.setCurrentPageAsync(page);
const created = existingPage ? [] : [page.id];
const mutated = [];
const keep = n => (created.push(n.id), n);
if (!existingPage) page.name = "Autonomous layout";
const titles={before:["Original network","8 stations · 2 workstreams"],expanded:["Branch added","8 existing stations preserved · 2 added · 0 moved"],collapsed:["Branch collapsed","1 descendant hidden · 10 positions preserved"]};
const title=titles[caseName];
const state=fixture.cases[caseName];
if(!state||!title)throw new Error("Unknown specimen case");
if(page.children.some(n=>n.name==="Spatial layout / "+caseName))throw new Error("Case already exists");
const vars={};
for(const key of ["color/canvas","color/text","color/route","geometry/route-stroke"]){
 const v=await figma.variables.getVariableByIdAsync(primitiveRefs.variableIds[key]);if(!v)throw new Error("Missing variable "+key);vars[key]=v;
}
function paint(role,opacity=1){
 const h=geometry.palette[role];const v=vars["color/"+role];if(!v)throw new Error("Missing role "+role);
 return figma.variables.setBoundVariableForPaint({type:"SOLID",color:{r:parseInt(h.slice(1,3),16)/255,g:parseInt(h.slice(3,5),16)/255,b:parseInt(h.slice(5,7),16)/255},opacity},"color",v);
}
const fonts=await figma.listAvailableFontsAsync();
const regular=fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Regular");
const strong=fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Semi Bold");
if(!regular||!strong)throw new Error("Missing Inter source fonts");
await figma.loadFontAsync(regular.fontName);await figma.loadFontAsync(strong.fontName);
const station=await figma.getNodeByIdAsync(graphRefs.atoms.masters.station.id);
const action=await figma.getNodeByIdAsync(graphRefs.actions.variants.Neutral);
if(station?.type!=="COMPONENT"||action?.type!=="COMPONENT")throw new Error("Required graph masters missing");
const props=graphRefs.atoms.masters.station.props;
const variant={};
for(const family of ["ring","pulse"]){
 const group=primitiveRefs.familyIds[family];if(!group)throw new Error("Missing family "+family);
 for(const v of group.variants){
  const node=await figma.getNodeByIdAsync(v.id);if(node?.type!=="COMPONENT")throw new Error("Missing "+v.id);
  variant[family+"/"+v.name]=node.id;
 }
}
if(!existingPage){page.backgrounds=[{type:"SOLID",color:paint("canvas").color}];mutated.push(page.id);}
const bounds=fixture.cases.expanded.bounds;
const margin=32,header=104;
const W=bounds[2]-bounds[0]+2*margin,H=bounds[3]-bounds[1]+header+margin;
const shift=[margin-bounds[0],header-bounds[1]];
const world=([x,y])=>[x+shift[0],y+shift[1]];
const map=keep(figma.createFrame());map.name="Spatial layout / "+caseName;map.resize(W,H);map.fills=[paint("canvas")];map.clipsContent=true;
map.x=page.children.filter(n=>n.id!==map.id).reduce((max,n)=>Math.max(max,n.x+n.width),0)+64;map.y=64;
function write(parent,name,value,size,role="text",bold=false){
 const t=keep(figma.createText());t.name=name;t.fontName=bold?strong.fontName:regular.fontName;t.fontSize=size;t.characters=value;t.fills=[paint(role)];parent.appendChild(t);return t;
}
const heading=keep(figma.createAutoLayout("VERTICAL",{name:"Study heading",itemSpacing:5}));heading.fills=[];map.appendChild(heading);heading.x=margin;heading.y=28;
write(heading,"Title",title[0],27,"text",true);write(heading,"Layout result",title[1],14,"route");
const plane=keep(figma.createFrame());plane.name="World plane";plane.resize(W,H);plane.fills=[];plane.clipsContent=true;map.appendChild(plane);plane.x=0;plane.y=0;
const grid=spatialPreset.canvas.grid;
let dots="";
for(let y=Math.ceil((header-shift[1])/grid.step)*grid.step;y+shift[1]<H;y+=grid.step)
 for(let x=Math.ceil(-shift[0]/grid.step)*grid.step;x+shift[0]<W;x+=grid.step){
  const [a,b]=world([x,y]);dots+="M "+a+" "+b+" l 0.01 0 ";
 }
const gridFrame=keep(figma.createNodeFromSvg('<svg xmlns="http://www.w3.org/2000/svg" width="'+W+'" height="'+H+'"><path d="'+dots+'" stroke="'+geometry.palette.route+'" stroke-width="'+grid.dotDiameter+'" stroke-linecap="round" fill="none"/></svg>'));
plane.appendChild(gridFrame);gridFrame.name="World grid";gridFrame.x=0;gridFrame.y=0;gridFrame.fills=[];gridFrame.clipsContent=false;
const gridVectors=gridFrame.findAllWithCriteria({types:["VECTOR"]});
if(gridVectors.length!==1)throw new Error("Grid vector missing");
for(const v of gridVectors){created.push(v.id);v.strokes=[paint("route",grid.opacity)];}
function drawRoute(r){
 const pad=fixture.preset.routeStroke;
 const [x0,y0,x1,y1]=r.bounds;
 const x=x0-pad,y=y0-pad,w=x1-x0+2*pad,h=y1-y0+2*pad;
 const svg='<svg xmlns="http://www.w3.org/2000/svg" width="'+w+'" height="'+h+'" viewBox="'+[x,y,w,h].join(" ")+'"><path d="'+r.path+'" fill="none" stroke="'+geometry.palette.route+'" stroke-width="'+fixture.preset.routeStroke+'" stroke-linecap="round" stroke-linejoin="round"/></svg>';
 const fr=keep(figma.createNodeFromSvg(svg));plane.appendChild(fr);fr.name="Route / "+r.from+" → "+r.to;fr.fills=[];fr.clipsContent=false;[fr.x,fr.y]=world([x,y]);
 const vectors=fr.findAllWithCriteria({types:["VECTOR"]});if(vectors.length!==1)throw new Error("Expected one route vector");
 const v=vectors[0];created.push(v.id);v.name="Analytic centerline";v.fills=[];v.strokes=[paint("route")];v.strokeAlign="CENTER";v.strokeCap="ROUND";v.strokeJoin="ROUND";v.strokeWeight=fixture.preset.routeStroke;v.setBoundVariable("strokeWeight",vars["geometry/route-stroke"]);
 if(r.continuity==="planned")v.dashPattern=primitiveSpec.shapeDefaults.dashPattern;
 const actual=[fr.x+v.x-shift[0],fr.y+v.y-shift[1],fr.x+v.x+v.width-shift[0],fr.y+v.y+v.height-shift[1]];
 const err=Math.max(...actual.map((p,j)=>Math.abs(p-r.bounds[j])));
 return {id:fr.id,vectorId:v.id,from:r.from,to:r.to,expected:r.bounds,actual,maxBoundsError:err,planned:r.continuity==="planned"};
}
const routeAudit=state.routes.map(drawRoute);
const anchor=graphSpec.station.anchors.center;
const stationAudit=[];
const controls=[];
function button(parent,name,label,x,y){
 const n=keep(action.createInstance());parent.appendChild(n);n.name=name;n.setProperties({[graphRefs.actions.labelKey]:label});n.x=x;n.y=y;return n;
}
for(const data of state.nodes.filter(n=>n.visible)){
 const n=keep(station.createInstance());plane.appendChild(n);n.name="Station / "+data.id;
 const stateId=variant["ring/State="+data.state];if(!stateId)throw new Error("Missing station state");
 const p={[props.Label]:data.label,[props.Owner]:data.owner,[props.State]:stateId,[props.ShowAttention]:!!data.attention};
 if(data.attention){const a=variant["pulse/Role="+data.attention];if(!a)throw new Error("Missing attention");p[props.Attention]=a;}
 n.setProperties(p);const [x,y]=world(data.center);n.x=x-anchor[0];n.y=y-anchor[1];
 const current=n.componentProperties;if(current[props.Label]?.value!==data.label||current[props.State]?.value!==stateId)throw new Error("Station property mismatch "+data.id);
 const labels=n.findAllWithCriteria({types:["TEXT"]}).filter(t=>t.visible);
 const footprint=fixture.preset.footprint;
 const maxRight=Math.max(...labels.map(t=>t.absoluteBoundingBox? t.absoluteBoundingBox.x+t.absoluteBoundingBox.width-map.x-x : 0));
 if(maxRight>footprint.right+0.5)throw new Error("Label footprint exceeded "+data.id);
 stationAudit.push({id:n.id,modelId:data.id,center:[n.x+anchor[0]-shift[0],n.y+anchor[1]-shift[1]],expected:data.center,labelRight:maxRight,masterId:(await n.getMainComponentAsync())?.id});
 if(data.id==="storefront"){
  const control=button(plane,"Branch action",caseName==="collapsed"?"Expand "+data.hiddenDescendants:"Collapse",x+42,y+28);
  if(control.x+control.width>x+footprint.right||control.y+control.height>y+footprint.bottom)throw new Error("Control footprint exceeded");
  controls.push({id:control.id,destination:caseName==="collapsed"?"expanded":"collapsed"});
 }
}
const top=button(map,"Study action",caseName==="before"?"Preview branch addition":"Original network",0,30);
top.x=W-margin-top.width;controls.push({id:top.id,destination:caseName==="before"?"expanded":"before"});
const descendants=map.findAllWithCriteria({types:["FRAME","VECTOR","TEXT","INSTANCE","ELLIPSE"]});
const counts={};let images=0;
for(const n of descendants){
 counts[n.type]=(counts[n.type]||0)+1;
 if("fills" in n&&Array.isArray(n.fills)&&n.fills.some(f=>f.type==="IMAGE"))images++;
}
const textFonts=[...new Set(map.findAllWithCriteria({types:["TEXT"]}).map(t=>typeof t.fontName==="object"?t.fontName.family:"mixed"))];
if(images||textFonts.some(f=>f!=="Inter"))throw new Error("Unexpected images or fonts");
return {createdNodeIds:created,mutatedNodeIds:mutated,pageId:page.id,mapId:map.id,caseName,frame:[W,H],worldOrigin:shift,stationAudit,routeAudit,controls,counts,images,textFonts};
