// Figma recipe. Prepend preset, specimen, primitiveSpec, geometry, refs, pageId and cameraFixture
// from the registered design fixtures. Reuses existing master components.
const page = await figma.getNodeByIdAsync(pageId);
if (!page || page.type !== "PAGE") throw new Error("Study page missing");
await figma.setCurrentPageAsync(page);
if (page.children.length) throw new Error("Study page is not empty");
const available = await figma.listAvailableFontsAsync();
const regular = available.find(f => f.fontName.family === "Inter" && f.fontName.style === "Regular");
const medium = available.find(f => f.fontName.family === "Inter" && f.fontName.style === "Semi Bold") || available.find(f => f.fontName.family === "Inter" && f.fontName.style === "Medium");
if (!regular || !medium) throw new Error("Missing atlas typefaces");
await figma.loadFontAsync(regular.fontName); await figma.loadFontAsync(medium.fontName);
const created = [];
const keep = n => (created.push(n.id), n);
const palette = {};
for (const role of ["canvas", "route", "text"]) {
  const v = await figma.variables.getVariableByIdAsync(refs.variableIds["color/" + role]);
  if (!v) throw new Error("Missing semantic token: " + role);
  palette[role] = v;
}
function color(role, opacity = 1) {
  const h = geometry.palette[role];
  const c = {r:parseInt(h.slice(1,3),16)/255,g:parseInt(h.slice(3,5),16)/255,b:parseInt(h.slice(5,7),16)/255};
  return figma.variables.setBoundVariableForPaint({type:"SOLID",color:c,opacity},"color",palette[role]);
}
page.backgrounds = [{type:"SOLID",color:color("canvas").color}];
const master = {};
for (const [family, item] of Object.entries(refs.familyIds)) {
  for (const variant of item.variants) {
    const n = await figma.getNodeByIdAsync(variant.id);
    if (!n || n.type !== "COMPONENT") throw new Error("Required primitive missing: " + variant.id);
    master[family + "/" + variant.name] = n;
  }
}
// This particular native Figma study uses centered, 1× planar camera poses.
// Other zoom/target/depth values are supported by Rust, but not this replay adapter.
if(preset.projection.zoom!==1||preset.projection.target.some(x=>x!==0)||preset.canvas.planeZ!==0)
  throw new Error("This native Figma specimen expects a centered, 1× z=0 camera");
const W = preset.viewport.width, H = preset.viewport.height;
const frame = (parent, name, w, h) => {
  const n = keep(figma.createFrame()); n.name = name; n.resize(w,h); n.fills = []; n.clipsContent = false;
  if (parent) parent.appendChild(n); n.x = 0; n.y = 0;
  return n;
};
const layout = (parent, name, direction, gap) => {
  const n = keep(figma.createAutoLayout(direction, {name,itemSpacing:gap})); n.fills = [];
  if (parent) parent.appendChild(n); return n;
};
const text = (parent, value, size, emph = false, role = "text") => {
  const n = keep(figma.createText()); n.fontName = emph ? medium.fontName : regular.fontName;
  n.fontSize=size; n.characters=value; n.fills=[color(role)]; parent.appendChild(n);
  return n;
};
const atlas=layout(null,"Spatial canvas study","VERTICAL",22);
atlas.paddingLeft=32;atlas.paddingRight=32;atlas.paddingTop=32;atlas.paddingBottom=32;atlas.fills=[color("canvas")];atlas.x=48;atlas.y=48;
text(atlas,"Spatial canvas / camera foundation",30,true);
text(atlas,"One graph. Three camera states. Geometry and semantic colors do not change.",14,false,"route");
const strip=layout(atlas,"Camera comparison","HORIZONTAL",20);
const world = ([x,y]) => [x + W/2,y + H/2];
function instance(parent, family, variant, anchor, at, angle, name) {
  const m=master[family+"/"+variant];
  if(!m)throw new Error("Missing variant: "+family+"/"+variant);
  const f=primitiveSpec.families.find(x=>x.id===family);
  if(!f)throw new Error("Missing family spec: "+family);
  const v=f.variants.find(x=>x.name===variant);
  if(!v)throw new Error("Missing variant spec: "+variant);
  const a=f.anchors || f.anchorsByPath?.[v.path];
  if(!a||!a[anchor])throw new Error("Missing anchor: "+anchor);
  const i=keep(m.createInstance());parent.appendChild(i);i.name=name;
  const radians=angle*Math.PI/180, c=Math.cos(radians), s=Math.sin(radians);
  const [ax,ay]=a[anchor],[x,y]=world(at);
  i.relativeTransform=[[c,-s,x-c*ax+s*ay],[s,c,y-s*ax-c*ay]];
  return i;
}
function blur(n, value) {
  if(value>=0.10) n.effects=[{type:"LAYER_BLUR",radius:value,visible:true}];
}
function grid(parent) {
  // One editable vector of small round strokes. The plane extends beyond the viewport.
  const side=1120, origin=side/2, step=preset.canvas.grid.step, r=preset.canvas.grid.dotDiameter/2;
  let d="";
  for(let y=-origin;y<=origin;y+=step)for(let x=-origin;x<=origin;x+=step)
    d+="M "+(origin+x-r/16)+" "+(origin+y)+" L "+(origin+x+r/16)+" "+(origin+y)+" ";
  const n=keep(figma.createNodeFromSvg('<svg xmlns="http://www.w3.org/2000/svg" width="'+side+'" height="'+side+'"><path d="'+d+'" stroke="'+geometry.palette.route+'" stroke-width="'+r*2+'" stroke-linecap="round" fill="none"/></svg>'));
  parent.appendChild(n);n.name="World grid · 40 units";n.x=W/2-origin;n.y=H/2-origin;n.fills=[];n.clipsContent=false;
  for(const v of n.findAllWithCriteria({types:["VECTOR"]})) {created.push(v.id);v.strokes=[color("route",preset.canvas.grid.opacity)];}
  return n;
}
const views=[];
for(const view of preset.views) {
  const col=layout(strip,view.label,"VERTICAL",8);
  text(col,view.label,19,true);
  text(col,view.focusEnabled?view.pitchDegrees+"° tilt · optical focus selected":view.projection==="perspective"?view.pitchDegrees+"° tilt · focus off":view.pitchDegrees+"° tilt · orthographic",13,false,"route");
  const vp=frame(col,view.id+" viewport",W,H);vp.fills=[color("canvas")];vp.clipsContent=true;
  vp.strokes=[color("route",0.30)];vp.strokeWeight=1;
  // Isolate the 3D scene from the filled viewport.
  const space=frame(vp,"Shared perspective space",W,H);
  const plane=frame(space,"World plane / z = 0",W,H);
  grid(plane);
  const routes=[],markers=[],labels=[],blurred=[];
  for(const route of specimen.routes) {
    const n=instance(plane,route.family,route.variant,route.anchor,route.at,route.rotationDegrees,"Route / "+route.id);
    routes.push(n.id);
    const projected=cameraFixture[view.id]["route/"+route.id];
    if(view.focusEnabled && projected.blurPx>=0.10){blur(n,projected.blurPx);blurred.push(n.id);}
  }
  for(const mark of specimen.markers) {
    const n=instance(plane,"ring","State="+mark.state,"center",mark.at,0,"Marker / "+mark.id);
    markers.push(n.id);
    const projected=cameraFixture[view.id]["marker/"+mark.id];
    if(view.focusEnabled&&projected.blurPx>=0.10){blur(n,projected.blurPx);blurred.push(n.id);}
    if(mark.attention)markers.push(instance(plane,"pulse","Role="+mark.attention,"center",mark.at,0,"Focus overlay / "+mark.id).id);
  }
  for(const mark of specimen.markers) {
    const label=text(vp,mark.label,14,mark.attention==="Focus");
    const projected=cameraFixture[view.id]["marker/"+mark.id];
    const [x,y]=projected.screen;
    const gap=Math.max(22,(mark.attention?19:10)*projected.scale+7);
    label.x=mark.labelSide==="left"?x-gap-label.width:x+gap;label.y=y-label.height/2;
    labels.push(label.id);
  }
  if(view.projection==="perspective") {
    vp.scene3d={perspective:preset.projection.distance,preserve3d:false};
    space.scene3d={perspective:-1,preserve3d:true};
    plane.transform3d={type:"FIXED_ORDER",translateZ:0,rotateX:view.pitchDegrees,rotateY:view.yawDegrees,rotateZ:view.rollDegrees};
    plane.transformOrigin={x:{unit:"PERCENT",value:50},y:{unit:"PERCENT",value:50}};
  }
  views.push({id:view.id,viewportId:vp.id,spaceId:space.id,planeId:plane.id,routeInstances:routes,markerInstances:markers,labels,blurred,pose:plane.transform3d,scene:vp.scene3d});
}
const foot=layout(atlas,"Engineering notes","VERTICAL",7);
text(foot,"World plane remains intact. Pan and zoom change the camera, not the graph.",14,true);
text(foot,"Optical blur is optional. Labels are screen-facing and projected by the shared Rust camera.",13,false,"route");
return {createdNodeIds:created,mutatedNodeIds:[page.id],atlasId:atlas.id,width:atlas.width,height:atlas.height,views};
