// Append to helpers, with atomRefs from create-atoms.js.
const nodes=[];const labels=[];
for(const v of atomRefs.actionVariants){
 const n=await graphMaster(v.id);nodes.push(n);
 const label=await figma.getNodeByIdAsync(v.labelId);
 if(!label||label.type!=="TEXT"||label.parent?.id!==n.id)throw new Error("Action label missing");
 labels.push(label);
}
const set=keep(figma.combineAsVariants(nodes,page));set.name="Graph / Action";set.description="An in-graph capsule control with editable text. Recommended and selected are local decision affordance treatments, not capability states. The host handles action intent.";
const labelKey=set.addComponentProperty("Label","TEXT","Choose");
for(const label of labels)label.componentPropertyReferences={characters:labelKey};
nodes.forEach((n,i)=>{n.x=24+i*128;n.y=24;});
set.resizeWithoutConstraints(24+nodes.length*128,72);set.x=1250;set.y=300;
return {createdNodeIds:created,mutatedNodeIds:[...nodes.map(n=>n.id),...labels.map(n=>n.id)],id:set.id,labelKey,variants:Object.fromEntries(atomRefs.actionVariants.map(v=>[v.name,v.id])),properties:set.componentPropertyDefinitions};
