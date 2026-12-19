// Append to helpers with atomRefs, actionRefs, groupRefs.
const stationMaster=await graphMaster(atomRefs.masters.station.id);
const routeMaster=await graphMaster(atomRefs.masters.route.id);
const stationKeys=atomRefs.masters.station.props;
function makeStation(parent,settings,name){
 const n=keep(stationMaster.createInstance());parent.appendChild(n);n.name=name;
 const p={};
 for(const [key,val] of Object.entries(settings))p[stationKeys[key]]=val;
 addProps(n,p);return n;
}
function state(name){return primitiveMasters["ring/State="+name].id;}
function attention(name){return primitiveMasters["pulse/Role="+name].id;}
function makeRoute(parent,treatment,name){
 const n=keep(routeMaster.createInstance());parent.appendChild(n);n.name=name;
 const m=primitiveMasters[(treatment.startsWith("Continuity")?"straight":"progress")+"/"+treatment];
 addProps(n,{[atomRefs.masters.route.props.Treatment]:m.id});return n;
}
async function actionInstance(parent,name,label,treatment){
 const n=keep((await graphMaster(actionRefs.variants[treatment])).createInstance());parent.appendChild(n);n.name=name;
 addProps(n,{[actionRefs.labelKey]:label});return n;
}
async function assemblyInstance(parent,group,state,name){
 const n=keep((await graphMaster(groupRefs.groups[group].variants[state])).createInstance());
 parent.appendChild(n);n.name=name;return n;
}
const review=auto(null,"Graph component atlas","VERTICAL",22);review.fills=[paint("canvas")];
review.paddingTop=32;review.paddingBottom=32;review.paddingLeft=32;review.paddingRight=32;review.x=40;review.y=40;
txt(review,"Title","Graph component library",30,"text",true);
txt(review,"Subtitle","Status, route treatment and local actions are independent. Every graph symbol remains linked to its primitive.",14,"route");
const top=auto(review,"Station and route families","HORIZONTAL",40);
const stations=auto(top,"Stations","VERTICAL",8);
txt(stations,"Heading","Capability stations",19,"text",true);
const samples=[
 ["Settled",{Label:"Catalog audit",Owner:"Human",State:state("Settled")}],
 ["Active",{Label:"Migration tools",Owner:"LLM",State:state("Active")}],
 ["Uncommitted",{Label:"Storefront",Owner:"Human",State:state("Uncommitted")}],
 ["Decision",{Label:"Import validation",Owner:"Human",State:state("Active"),Attention:attention("Decision"),ShowAttention:true}],
 ["Blocked + focus + paused",{Label:"Price mapping",Owner:"LLM",State:state("Active"),Attention:attention("Blocked"),ShowAttention:true,ShowFocus:true,Paused:true}],
 ["Review",{Label:"Catalog preview",Owner:"Human",State:state("Active"),Attention:attention("Review"),ShowAttention:true}]
];
const stationIds=[];
for(let i=0;i<samples.length;i+=2){
 const row=auto(stations,"Station samples","HORIZONTAL",12);
 for(const [label,settings] of samples.slice(i,i+2)){
  const cell=auto(row,label,"VERTICAL",0);
  txt(cell,"State caption",label,12,"route");
  const n=makeStation(cell,settings,label);stationIds.push(n.id);
 }
}
const right=auto(top,"Route and actions","VERTICAL",12);
txt(right,"Heading","Route treatment",19,"text",true);
const routeIds=[];
for(let i=0;i<graphSpec.routeSection.treatments.length;i+=3){
 const row=auto(right,"Route samples","HORIZONTAL",16);
 for(const treatment of graphSpec.routeSection.treatments.slice(i,i+3)){
  const cell=auto(row,treatment,"VERTICAL",0);
  const n=makeRoute(cell,treatment,treatment);routeIds.push(n.id);
  txt(cell,"Treatment caption",treatment.replace("Continuity=","").replace("Fraction=","Coverage "),12,"route");
 }
}
txt(right,"Heading","Action treatments",19,"text",true);
const actions=auto(right,"Actions","HORIZONTAL",12);
for(const role of graphSpec.action.treatments){
 const cell=auto(actions,role,"VERTICAL",8);
 await actionInstance(cell,role,role==="Neutral"?"Expand 1":role==="Recommended"?"Pilot 10 signs":"Selected",role);
 txt(cell,"Treatment caption",role,12,"route");
}
const br=auto(review,"Branch library","VERTICAL",10);
txt(br,"Heading","Expandable branch gate",19,"text",true);
const branchRow=auto(br,"Branch states","HORIZONTAL",24);
const branches=[];
for(const status of graphSpec.branchGate.states){
 const cell=auto(branchRow,status,"VERTICAL",6);txt(cell,"Variant caption",status,13,"route");
 const n=await assemblyInstance(cell,"branch",status,status);branches.push(n.id);
}
const dec=auto(review,"Decision library","VERTICAL",10);
txt(dec,"Heading","Decision switch",19,"text",true);
const decisionRow=auto(dec,"Decision states","HORIZONTAL",12);
const decisions=[];
for(const status of graphSpec.decisionSwitch.states){
 const cell=auto(decisionRow,status,"VERTICAL",6);txt(cell,"Variant caption",status==="Pending"?"Awaiting choice":status+" selected",13,"route");
 const n=await assemblyInstance(cell,"decision",status,status);decisions.push(n.id);
}
txt(review,"Note","Prototype interactions switch presentation variants. No external actions or project state writes occur.",13,"route");
const lab=keep(figma.createFrame());lab.name="Graph prototype · Catalog migration";lab.resize(720,690);lab.x=40;lab.y=review.y+review.height+80;lab.fills=[paint("canvas")];lab.clipsContent=true;
const title=txt(lab,"Title","Catalog migration",26,"text",true);title.x=32;title.y=28;
const hint=txt(lab,"Instructions","Click the branch gate or choose a validation path.",13,"route");hint.x=32;hint.y=65;
const x=252;
const routePlacements=[[x,128],[x,312],[x,424]];
const labRouteIds=[];
for(const at of routePlacements){
 const n=makeRoute(lab,"Continuity=Solid","Main route");
 place(n,lab,"Main route",graphSpec.routeSection.anchors.in,at,90);
 labRouteIds.push(n.id);
}
const start=makeStation(lab,{Label:"Catalog audit",Owner:"Human",State:state("Settled")},"Start station");
place(start,lab,"Start station",graphSpec.station.anchors.center,[x,128]);
const branch=await assemblyInstance(lab,"branch","Collapsed","Migration branch");
place(branch,lab,"Migration branch",graphSpec.branchGate.anchors.in,[x,240]);
const decision=await assemblyInstance(lab,"decision","Pending","Import decision");
place(decision,lab,"Import decision",graphSpec.decisionSwitch.anchors.in,[x,536]);
const moved=[];
for(const id of [atomRefs.masters.station.id,atomRefs.masters.route.id,actionRefs.id,groupRefs.groups.branch.id,groupRefs.groups.decision.id]){
 const n=await figma.getNodeByIdAsync(id);n.x=review.x+review.width+100;moved.push(id);
}
return {createdNodeIds:created,mutatedNodeIds:moved,atlasId:review.id,atlasBounds:[review.width,review.height],stationSamples:stationIds,routeSamples:routeIds,branchSamples:branches,decisionSamples:decisions,lab:{id:lab.id,start:start.id,branch:branch.id,decision:decision.id,routes:labRouteIds}};
