// Append to helpers with atomRefs and actionRefs from the previous results.
const stationMaster=await graphMaster(atomRefs.masters.station.id);
const routeMaster=await graphMaster(atomRefs.masters.route.id);
const stationKeys=atomRefs.masters.station.props;
async function station(parent,at,settings,name){
 const n=keep(stationMaster.createInstance());place(n,parent,name,graphSpec.station.anchors.center,at);
 const p={};
 for(const [key,value] of Object.entries(settings))p[stationKeys[key]]=value;
 addProps(n,p);return n;
}
async function action(parent,treatment,label,name,x,y){
 const n=keep((await graphMaster(actionRefs.variants[treatment])).createInstance());
 parent.appendChild(n);n.name=name;addProps(n,{[actionRefs.labelKey]:label});n.x=x;n.y=y;return n;
}
function route(parent,at,angle,name,treatment="Continuity=Solid"){
 const n=keep(routeMaster.createInstance());
 place(n,parent,name,graphSpec.routeSection.anchors.in,at,angle);
 const key=atomRefs.masters.route.props.Treatment;
 const m=primitiveMasters[(treatment.startsWith("Continuity")?"straight":"progress")+"/"+treatment];
 addProps(n,{[key]:m.id});return n;
}
const branchVariants=[];
const branch=graphSpec.branchGate;
for(const state of branch.states){
 const c=component("Branch="+state,branch.frame,"A branch preview gate with stable route attachment points. Expanding shows a sample child; does not move other graph nodes or execute a task.");
 primitive(c,"junction","Branch=Right","in",branch.anchors.in,0,1,"Branch junction");
 if(state==="Expanded"){
  route(c,branch.anchors.branch,90,"Child route");
  await station(c,branch.anchors.expandedEnd,{Label:branch.example.childLabel,Owner:branch.example.owner,State:primitiveMasters["ring/State=Uncommitted"].id},"Child station");
 }
 const gate=await action(c,"Neutral",state==="Expanded"?branch.example.expandedLabel:branch.example.collapsedLabel,"Branch action",...branch.gateAt);
 c.x=1250+branchVariants.length*400;c.y=440;
 branchVariants.push({id:c.id,state,gateId:gate.id});
}
const decisionVariants=[];
const decision=graphSpec.decisionSwitch;
for(const state of decision.states){
 const c=component("Choice="+state,decision.frame,"Decision fork with human-readable question, a recommended path and alternative. The local prototype previews selection; the host must accept or record an intent.");
 primitive(c,"junction","Branch=Right","in",decision.anchors.in,0,1,"Decision junction");
 await station(c,decision.anchors.in,{Label:decision.example.question,Owner:decision.example.owner,State:primitiveMasters["ring/State=Active"].id,Attention:primitiveMasters["pulse/Role=Decision"].id,ShowAttention:true},"Decision station");
 const rec=await action(c,state==="Recommended"?"Selected":"Recommended",decision.example.recommended,"Recommended action",0,decision.anchors.recommended[1]-12);
 rec.x=decision.anchors.recommended[0]-rec.width+6;
 const alt=await action(c,state==="Alternative"?"Selected":"Neutral",decision.example.alternative,"Alternative action",decision.anchors.alternative[0]-6,decision.anchors.alternative[1]-12);
 const recLabel=await styleText(c,"Recommendation","Recommended","metadata","decision");
 recLabel.x=rec.x;recLabel.y=rec.y-20;
 const feedback=await styleText(c,"Local choice",state==="Pending"?"Awaiting choice":"Selected locally: "+(state==="Recommended"?decision.example.recommended:decision.example.alternative),"metadata","text");
 feedback.x=24;feedback.y=164;
 let clearId=null;
 if(state!=="Pending"){
  const clear=await action(c,"Neutral","Clear choice","Clear action",278,158);
  clearId=clear.id;
 }
 c.x=1250+decisionVariants.length*450;c.y=760;
 decisionVariants.push({id:c.id,state,recommendedId:rec.id,alternativeId:alt.id,clearId});
}
return {createdNodeIds:created,branchVariants,decisionVariants};
