// Top-level Figma script helper. Prepend graphSpec, primitiveSpec, geometry,
// primitiveRefs, pageId and (after foundations) graphRefs.
const page=await figma.getNodeByIdAsync(pageId);
if(!page||page.type!=="PAGE")throw new Error("Graph component page missing");
await figma.setCurrentPageAsync(page);
const fonts=await figma.listAvailableFontsAsync();
const regular=fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Regular");
const strong=fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Semi Bold")||fonts.find(f=>f.fontName.family==="Inter"&&f.fontName.style==="Medium");
if(!regular||!strong)throw new Error("Missing Inter fonts");
await figma.loadFontAsync(regular.fontName);await figma.loadFontAsync(strong.fontName);
const created=[];const keep=n=>(created.push(n.id),n);
const tokens={};
for(const [name,id] of Object.entries(primitiveRefs.variableIds)){
 if(!name.startsWith("color/")&&!name.startsWith("geometry/"))continue;
 const v=await figma.variables.getVariableByIdAsync(id);if(!v)throw new Error("Missing variable "+name);tokens[name]=v;
}
function paint(role,opacity=1){
 const h=geometry.palette[role];
 const c={r:parseInt(h.slice(1,3),16)/255,g:parseInt(h.slice(3,5),16)/255,b:parseInt(h.slice(5,7),16)/255};
 const v=tokens["color/"+role];if(!v)throw new Error("Missing palette role "+role);
 return figma.variables.setBoundVariableForPaint({type:"SOLID",color:c,opacity},"color",v);
}
const primitiveMasters={};
for(const [family,group] of Object.entries(primitiveRefs.familyIds)){
 for(const variant of group.variants){
  const n=await figma.getNodeByIdAsync(variant.id);
  if(!n||n.type!=="COMPONENT")throw new Error("Missing master "+variant.id);
  primitiveMasters[family+"/"+variant.name]=n;
 }
}
function component(name,size,description){
 const n=keep(figma.createComponent());n.name=name;n.resize(...size);n.fills=[];n.clipsContent=false;n.description=description;return n;
}
function frame(parent,name,size,x=0,y=0){
 const n=keep(figma.createFrame());n.name=name;n.resize(...size);n.fills=[];n.clipsContent=false;
 parent.appendChild(n);n.x=x;n.y=y;return n;
}
function auto(parent,name,direction,gap=0){
 const n=keep(figma.createAutoLayout(direction,{name,itemSpacing:gap}));n.fills=[];
 if(parent)parent.appendChild(n);return n;
}
function txt(parent,name,value,size=14,role="text",bold=false){
 const n=keep(figma.createText());n.name=name;n.fontName=bold?strong.fontName:regular.fontName;n.fontSize=size;n.characters=value;n.fills=[paint(role)];parent.appendChild(n);return n;
}
async function styleText(parent,name,value,styleKey,role="text"){
 const n=txt(parent,name,value,graphSpec.tokens[styleKey+"-size"]||13,role);
 const id=graphRefs.styles[styleKey];
 if(!id)throw new Error("Missing style "+styleKey);
 await n.setTextStyleIdAsync(id);n.fills=[paint(role,styleKey==="metadata"&&role==="text"?graphSpec.appearance.metadataOpacity:1)];return n;
}
function place(instance,parent,name,localAnchor,at,angle=0,scale=1){
 parent.appendChild(instance);instance.name=name;
 if(scale!==1)instance.rescale(scale);
 const r=angle*Math.PI/180,c=Math.cos(r),s=Math.sin(r),[ax,ay]=localAnchor.map(x=>x*scale),[x,y]=at;
 instance.relativeTransform=[[c,-s,x-c*ax+s*ay],[s,c,y-s*ax-c*ay]];
 return instance;
}
function primitive(parent,family,variant,anchor,at,angle=0,scale=1,name=family){
 const f=primitiveSpec.families.find(x=>x.id===family);
 if(!f)throw new Error("Missing primitive family");
 const v=f.variants.find(x=>x.name===variant);if(!v)throw new Error("Missing variant "+variant);
 const a=f.anchors||f.anchorsByPath?.[v.path];if(!a||!a[anchor])throw new Error("Missing anchor "+anchor);
 const m=primitiveMasters[family+"/"+variant];if(!m)throw new Error("Missing primitive master");
 return place(keep(m.createInstance()),parent,name,a[anchor],at,angle,scale);
}
function preferred(list){return list.map(n=>({type:"COMPONENT",key:n.key}));}
function swap(owner,name,node,masters){
 const key=owner.addComponentProperty(name,"INSTANCE_SWAP",masters[0].id);
 owner.editComponentProperty(key,{preferredValues:preferred(masters)});
 node.componentPropertyReferences={...node.componentPropertyReferences,mainComponent:key};return key;
}
function boolean(owner,name,node,initial){
 const key=owner.addComponentProperty(name,"BOOLEAN",initial);node.visible=initial;
 node.componentPropertyReferences={...node.componentPropertyReferences,visible:key};return key;
}
function stringProp(owner,name,node,initial){
 const key=owner.addComponentProperty(name,"TEXT",initial);
 node.componentPropertyReferences={...node.componentPropertyReferences,characters:key};return key;
}
async function graphMaster(id){
 const n=await figma.getNodeByIdAsync(id);if(!n||n.type!=="COMPONENT")throw new Error("Graph master missing "+id);return n;
}
function addProps(instance,values){instance.setProperties(values);return instance;}
