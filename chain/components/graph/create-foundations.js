// Append to figma-helpers.js. This creates only the missing composition tokens.
if(page.children.length)throw new Error("New graph page is not empty");
page.backgrounds=[{type:"SOLID",color:paint("canvas").color}];
const collections=await figma.variables.getLocalVariableCollectionsAsync();
if(collections.some(c=>c.name==="Chain / Composition"))throw new Error("Composition variables already exist; inspect before retry");
const c=figma.variables.createVariableCollection("Chain / Composition");
c.renameMode(c.modes[0].modeId,"Default");
const vars={};
for(const [name,value] of Object.entries(graphSpec.tokens)){
 const v=figma.variables.createVariable("component/"+name,c,"FLOAT");
 v.setValueForMode(c.modes[0].modeId,value);
 v.scopes=name.endsWith("size")?["FONT_SIZE"]:["GAP"];
 v.setVariableCodeSyntax("WEB","var(--chain-component-"+name+")");vars[name]=v.id;
}
const styles={};
for(const [key,name,size,font] of [
 ["label","Chain / Graph / Label",graphSpec.tokens["label-size"],strong.fontName],
 ["metadata","Chain / Graph / Metadata",graphSpec.tokens["metadata-size"],regular.fontName],
 ["action-label","Chain / Graph / Action",graphSpec.tokens["action-label-size"],strong.fontName],
]){
 const s=figma.createTextStyle();s.name=name;s.fontName=font;s.fontSize=size;s.lineHeight={unit:"AUTO"};
 styles[key]=s.id;
}
return {createdNodeIds:[],mutatedNodeIds:[page.id],collectionId:c.id,vars,styles};
