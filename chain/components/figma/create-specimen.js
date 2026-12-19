// Prepend geometry, manifest, variableIds, familyIds and pageId.
const page=await figma.getNodeByIdAsync(pageId);
if(!page || page.type!=="PAGE")throw new Error("Target page not found");
await figma.setCurrentPageAsync(page);
if(page.children.some(n=>n.name==="Primitive atlas"))throw new Error("Atlas already exists");
const fonts=await figma.listAvailableFontsAsync();
const regular=fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Regular");
const strong=fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Semi Bold") || fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Medium");
if(!regular||!strong)throw new Error("Required Inter fonts unavailable");
await figma.loadFontAsync(regular.fontName);await figma.loadFontAsync(strong.fontName);
const vars={};
for(const role of ["text","canvas","route"]){
  const variable=await figma.variables.getVariableByIdAsync(variableIds["color/"+role]);
  if(!variable)throw new Error("Missing variable "+role);
  vars[role]=variable;
}
function paint(role){
  const hex=geometry.palette[role];
  return figma.variables.setBoundVariableForPaint({type:"SOLID",color:{r:parseInt(hex.slice(1,3),16)/255,g:parseInt(hex.slice(3,5),16)/255,b:parseInt(hex.slice(5,7),16)/255}},"color",vars[role]);
}
const created=[];
const keep=n=>(created.push(n.id),n);
function layout(parent,name,direction,gap){
  const n=keep(figma.createAutoLayout(direction,{name,itemSpacing:gap}));
  n.fills=[];
  if(parent)parent.appendChild(n);
  return n;
}
function text(parent,value,size,bold=false,role="text",width=null){
  const n=keep(figma.createText());n.fontName=bold?strong.fontName:regular.fontName;n.fontSize=size;n.characters=value;n.fills=[paint(role)];
  parent.appendChild(n);
  if(width){n.textAutoResize="HEIGHT";n.resize(width,n.height);}
  return n;
}
const atlas=layout(null,"Primitive atlas","VERTICAL",12);
atlas.fills=[paint("canvas")];atlas.paddingLeft=32;atlas.paddingRight=32;atlas.paddingTop=32;atlas.paddingBottom=32;atlas.x=40;atlas.y=40;
const header=layout(atlas,"Heading","VERTICAL",8);
text(header,"Lattice Chain / Primitive library",30,true);
text(header,"Shared geometry and semantic meaning  ·  Editable Figma instances  ·  40-unit base grid",14,false,"route");
const rows=[];
const labelCopy={
 straight:"Centerline and continuity",fillet:"Circular tangent transitions",junction:"Through path and branch",ring:"Capability state",capsule:"Neutral enclosure",pulse:"Independent attention and focus",anchor:"Authoring attachment only",progress:"Continuous coverage samples"
};
for(const family of manifest.families){
  const row=layout(atlas,family.name,"HORIZONTAL",12);row.counterAxisAlignItems="CENTER";
  const heading=layout(row,"Family label","VERTICAL",5);
  text(heading,family.name.split(" / ")[1],18,true,"text",200);
  text(heading,labelCopy[family.id],12,false,"route",200);
  const item=familyIds[family.id];if(!item)throw new Error("No family "+family.id);
  const ids=[];
  for(const [index,variant] of family.variants.entries()){
    const info=item.variants[index];
    if(!info)throw new Error("No variant "+variant.name);
    const master=await figma.getNodeByIdAsync(info.id);
    if(!master||master.type!=="COMPONENT")throw new Error("Missing master "+info.id);
    const cell=layout(row,variant.label,"VERTICAL",0);cell.counterAxisAlignItems="CENTER";
    const instance=keep(master.createInstance());cell.appendChild(instance);
    const label=text(cell,variant.label,12,false,"text");label.textAlignHorizontal="CENTER";
    ids.push(instance.id);
  }
  rows.push({family:family.id,instances:ids});
}
const footer=layout(atlas,"Composition rules","VERTICAL",6);
text(footer,"Composition rules",14,true);
text(footer,"Color represents meaning; route geometry stays neutral. Attention overlays are separate from capability state.",13,false,"route");
text(footer,"Rotation and mirroring reuse the same geometry. Named anchors are specified in the repository.",13,false,"route");
return {createdNodeIds:created,atlasId:atlas.id,width:atlas.width,height:atlas.height,rows};
