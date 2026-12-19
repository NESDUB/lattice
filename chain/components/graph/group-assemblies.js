// Append to helpers with assemblyRefs.
const groups={};
for(const [kind,entries,name,y] of [
 ["branch",assemblyRefs.branchVariants,"Graph / Branch gate",440],
 ["decision",assemblyRefs.decisionVariants,"Graph / Decision switch",820]
]){
 const nodes=[];for(const entry of entries)nodes.push(await graphMaster(entry.id));
 const set=keep(figma.combineAsVariants(nodes,page));set.name=name;
 set.description=kind==="branch"?"Expandable branch composition. Toggle locally in prototype; the real host receives SetBranchExpanded.":"Local decision preview with recommended and alternative choices. Selecting or clearing records intent only; the host owns persistence and execution.";
 const pad=24,gap=32;
 nodes.forEach((n,i)=>{n.x=pad+i*(n.width+gap);n.y=pad;});
 set.resizeWithoutConstraints(pad*2+nodes.reduce((sum,n)=>sum+n.width,0)+gap*(nodes.length-1),Math.max(...nodes.map(n=>n.height))+2*pad);
 set.x=1250;set.y=y;
 groups[kind]={id:set.id,variants:Object.fromEntries(entries.map(e=>[e.state,e.id])),properties:set.componentPropertyDefinitions};
}
return {createdNodeIds:created,mutatedNodeIds:[...assemblyRefs.branchVariants,...assemblyRefs.decisionVariants].map(v=>v.id),groups};
