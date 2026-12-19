// Append to helpers with assemblyRefs and groupRefs.
const b=groupRefs.groups.branch.variants,d=groupRefs.groups.decision.variants;
const connections=[];
for(const v of assemblyRefs.branchVariants)connections.push([v.gateId,b[v.state==="Expanded"?"Collapsed":"Expanded"],"Toggle branch"]);
for(const v of assemblyRefs.decisionVariants){
 if(v.state!=="Recommended")connections.push([v.recommendedId,d.Recommended,"Select recommended"]);
 if(v.state!=="Alternative")connections.push([v.alternativeId,d.Alternative,"Select alternative"]);
 if(v.clearId)connections.push([v.clearId,d.Pending,"Clear selection"]);
}
const results=[];
for(const [source,dest,purpose] of connections){
 const n=await figma.getNodeByIdAsync(source),to=await figma.getNodeByIdAsync(dest);
 if(!n||n.type!=="INSTANCE"||!to||to.type!=="COMPONENT")throw new Error("Missing interaction endpoint");
 const before=await n.getInteractionsAsync();
 if(before.length)throw new Error("Existing interaction; inspect before writing "+source);
 const interaction=await n.createInteractionAsync({trigger:{type:"ON_CLICK"},actions:[{type:"CHANGE_TO",destinationId:dest,transition:{type:"SMART_ANIMATE",easing:{type:"EASE_IN_AND_OUT"},duration:0.22}}]});
 const readback=await n.getInteractionsAsync();
 const checked=readback.find(i=>i.id===interaction.id);
 if(!checked||checked.trigger.type!=="ON_CLICK"||checked.actions.length!==1||checked.actions[0].type!=="CHANGE_TO"||checked.actions[0].destinationId!==dest)throw new Error("Interaction audit failed "+source);
 results.push({source,dest,purpose,interaction:checked});
}
return {createdNodeIds:[],mutatedNodeIds:connections.map(c=>c[0]),connections:results};
