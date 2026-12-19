// Append to figma-helpers.js with graphRefs from the foundation result.
if(page.children.length)throw new Error("Graph masters already exist");
const gap=await figma.variables.getVariableByIdAsync(graphRefs.vars["label-gap"]);
const pad=await figma.variables.getVariableByIdAsync(graphRefs.vars["action-padding-x"]);
if(!gap||!pad)throw new Error("Missing composition measures");
const s=graphSpec.station;
const station=component("Graph / Station",s.frame,"A capability marker with stable center attachment. State, attention, focused and paused are independent. Labels and owner can be overridden; does not mutate the project.");
const symbol=frame(station,"Marker envelope",[72,s.frame[1]]);
const ring=primitive(symbol,"ring","State=Uncommitted","center",s.anchors.center,0,1,"Capability state");
const attention=primitive(symbol,"pulse","Role=Decision","center",s.anchors.center,0,1,"Attention");
const focus=primitive(symbol,"pulse","Role=Focus","center",s.anchors.center,0,s.focusScale,"Focus");
const labels=auto(station,"Label cluster","VERTICAL",graphSpec.tokens["label-gap"]);
labels.x=s.anchors.label[0];labels.y=s.anchors.label[1];labels.setBoundVariable("itemSpacing",gap);
const title=await styleText(labels,"Capability label","Capability","label");
const meta=auto(labels,"Metadata","HORIZONTAL",graphSpec.tokens["label-gap"]);meta.setBoundVariable("itemSpacing",gap);
const owner=await styleText(meta,"Owner","Human","metadata","text");
const paused=await styleText(meta,"Paused","· Paused","metadata","text");
const stationProps={
 Label:stringProp(station,"Label",title,"Capability"),
 Owner:stringProp(station,"Owner",owner,"Human"),
 State:swap(station,"State",ring,s.stateVariants.map(v=>primitiveMasters["ring/State="+v])),
 Attention:swap(station,"Attention",attention,s.attentionVariants.map(v=>primitiveMasters["pulse/Role="+v])),
 ShowAttention:boolean(station,"Show attention",attention,false),
 ShowFocus:boolean(station,"Show focus",focus,false),
 Paused:boolean(station,"Paused",paused,false)
};
station.x=1250;station.y=70;
const routeSpec=graphSpec.routeSection;
const route=component("Graph / Route section",routeSpec.frame,"Fixed-length specimen of a route treatment. The runtime supports arbitrary path geometry and continuous fraction. Planned and progress treatments are mutually exclusive.");
const track=primitive(route,"straight","Continuity=Solid","in",routeSpec.anchors.in,0,1,"Track");
const routeProps={Treatment:swap(route,"Treatment",track,routeSpec.treatments.map(v=>primitiveMasters[(v.startsWith("Continuity")?"straight":"progress")+"/"+v]))};
route.x=1250;route.y=200;
const actionVariants=[];
for(const name of graphSpec.action.treatments){
 const c=component("Treatment="+name,[100,graphSpec.action.height],"Graph-local action treatment; selecting an option is not execution.");
 const roles=graphSpec.action.roles[name];
 c.layoutMode="HORIZONTAL";c.primaryAxisSizingMode="AUTO";c.counterAxisSizingMode="FIXED";
 c.primaryAxisAlignItems="CENTER";c.counterAxisAlignItems="CENTER";
 c.paddingLeft=graphSpec.tokens["action-padding-x"];c.paddingRight=graphSpec.tokens["action-padding-x"];
 c.setBoundVariable("paddingLeft",pad);c.setBoundVariable("paddingRight",pad);
 c.fills=[paint(roles.fill)];c.strokes=[paint(roles.stroke)];
 c.strokeWeight=2;c.strokeAlign="INSIDE";c.setBoundVariable("strokeWeight",tokens["geometry/detail-stroke"]);
 c.cornerRadius=12;
 for(const key of ["topLeftRadius","topRightRadius","bottomLeftRadius","bottomRightRadius"])c.setBoundVariable(key,tokens["geometry/capsule-radius"]);
 const label=await styleText(c,"Action label","Choose","action-label",roles.text);
 c.x=1250+actionVariants.length*160;c.y=300;
 actionVariants.push({id:c.id,name, labelId:label.id,width:c.width,height:c.height});
}
return {createdNodeIds:created,masters:{station:{id:station.id,props:stationProps},route:{id:route.id,props:routeProps}},actionVariants,
  stationProperties:station.componentPropertyDefinitions,routeProperties:route.componentPropertyDefinitions};
