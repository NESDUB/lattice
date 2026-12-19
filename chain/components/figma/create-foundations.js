/**
 * createVariableCollection
 *
 * Creates a new Figma variable collection with the specified name and modes.
 * If `modeNames` has more than one entry, the first mode is renamed from
 * Figma's default "Mode 1" to the first name, and additional modes are added.
 *
 * @param {string} name - The display name of the collection (e.g. "Color", "Spacing").
 * @param {string[]} modeNames - Ordered list of mode names (e.g. ["Light", "Dark"] or ["Value"]).
 * @returns {Promise<{
 *   collection: VariableCollection,
 *   modeIds: Record<string, string>
 * }>}
 *   `modeIds` maps each mode name to its modeId string.
 */
async function createVariableCollection(name, modeNames) {
  if (!modeNames || modeNames.length === 0) {
    throw new Error('createVariableCollection: modeNames must have at least one entry.')
  }

  // Create the collection — Figma always creates it with one mode named "Mode 1".
  const collection = figma.variables.createVariableCollection(name)

  // modeIds accumulator
  const modeIds = {}

  // Rename the default first mode
  const defaultMode = collection.modes[0]
  collection.renameMode(defaultMode.modeId, modeNames[0])
  modeIds[modeNames[0]] = defaultMode.modeId

  // Add additional modes
  for (let i = 1; i < modeNames.length; i++) {
    const newModeId = collection.addMode(modeNames[i])
    modeIds[modeNames[i]] = newModeId
  }

  return { collection, modeIds }
}

/**
 * createSemanticTokens
 *
 * Creates a batch of Figma variables in the given collection, one per entry in
 * `tokenMap`. Supports raw values, variable alias references, code syntax, and
 * scopes. Returns a map of token name → Variable for use in subsequent steps.
 *
 * @param {VariableCollection} collection - The target variable collection.
 * @param {Record<string, string>} modeIds - Map of {modeName: modeId} from createVariableCollection.
 * @param {Array<{
 *   name: string,
 *   type: 'COLOR' | 'FLOAT' | 'STRING' | 'BOOLEAN' | 'TIMING' | 'EASING',
 *   values: Record<string, string | number | boolean | MotionEasing | {type: 'VARIABLE_ALIAS', id: string}>,
 *   scopes?: VariableScope[],
 *   codeSyntax?: {WEB?: string, ANDROID?: string, iOS?: string}
 * }>} tokenMap - Ordered list of token definitions.
 *   - `name`: Variable name using slash hierarchy (e.g. "color/bg/primary").
 *   - `type`: Figma variable type.
 *   - `values`: Map of {modeName: value}. Values can be raw (hex string for COLOR,
 *     number for FLOAT) or alias objects {type: 'VARIABLE_ALIAS', id: variableId}.
 *     For COLOR, raw values are accepted as hex strings ("#rrggbb" or "#rrggbbaa")
 *     and converted to {r, g, b, a} automatically.
 *   - `scopes`: Array of VariableScope strings. Omit to use [] (hidden/primitive).
 *   - `codeSyntax`: Platform code syntax strings. Omit to skip.
 * @returns {Promise<{variables: Record<string, Variable>}>}
 *   `variables` maps each token name to its created Variable object.
 */
async function createSemanticTokens(collection, modeIds, tokenMap) {
  const variables = {}

  for (const token of tokenMap) {
    // Create the variable
    const variable = figma.variables.createVariable(token.name, collection, token.type)

    // Set values for each mode
    for (const [modeName, rawValue] of Object.entries(token.values)) {
      const modeId = modeIds[modeName]
      if (!modeId) {
        throw new Error(
          `createSemanticTokens: mode "${modeName}" not found in modeIds for token "${token.name}". ` +
            `Available modes: ${Object.keys(modeIds).join(', ')}`,
        )
      }

      let value = rawValue

      // Convert hex strings to Figma RGBA for COLOR type
      if (token.type === 'COLOR' && typeof rawValue === 'string' && rawValue.startsWith('#')) {
        value = hexToFigmaColor(rawValue)
      }

      variable.setValueForMode(modeId, value)
    }

    // Set scopes (default: empty array = hidden from property pickers / primitives)
    variable.scopes = token.scopes || []

    // Set code syntax per platform
    if (token.codeSyntax) {
      if (token.codeSyntax.WEB) {
        variable.setVariableCodeSyntax('WEB', token.codeSyntax.WEB)
      }
      if (token.codeSyntax.ANDROID) {
        variable.setVariableCodeSyntax('ANDROID', token.codeSyntax.ANDROID)
      }
      if (token.codeSyntax.iOS) {
        variable.setVariableCodeSyntax('iOS', token.codeSyntax.iOS)
      }
    }

    variables[token.name] = variable
  }

  return { variables }
}

/**
 * Converts a hex color string to a Figma RGBA object.
 * Supports "#rgb", "#rrggbb", and "#rrggbbaa".
 *
 * @param {string} hex
 * @returns {{ r: number, g: number, b: number, a: number }}
 */
function hexToFigmaColor(hex) {
  let h = hex.replace('#', '')

  // Expand shorthand #rgb → #rrggbb
  if (h.length === 3) {
    h = h
      .split('')
      .map((c) => c + c)
      .join('')
  }

  const r = parseInt(h.substring(0, 2), 16) / 255
  const g = parseInt(h.substring(2, 4), 16) / 255
  const b = parseInt(h.substring(4, 6), 16) / 255
  const a = h.length === 8 ? parseInt(h.substring(6, 8), 16) / 255 : 1

  return { r, g, b, a }
}


// Prepend geometry and manifest (geometry.json and primitives.json).

const prior=await figma.variables.getLocalVariableCollectionsAsync();
if(prior.some(c=>c.name.startsWith("Chain / "))) throw new Error("Chain collections already exist; inspect before retry.");
const p=await createVariableCollection("Chain / Raw",["Value"]);
const s=await createVariableCollection("Chain / Semantic",["Meaning"]);
const g=await createVariableCollection("Chain / Geometry",["Default"]);
const syntax=name=>({WEB:"var(--chain-"+name.replaceAll("/","-")+")"});
const raw=await createSemanticTokens(p.collection,p.modeIds,Object.entries(geometry.palette).map(([name,hex])=>({name:"rgba/"+hex.slice(1).toLowerCase(),type:"COLOR",values:{Value:hex},scopes:[],codeSyntax:syntax("rgba/"+hex.slice(1).toLowerCase())})));
const semantic=await createSemanticTokens(s.collection,s.modeIds,Object.entries(geometry.palette).map(([name,hex])=>({name:"color/"+name,type:"COLOR",values:{Meaning:{type:"VARIABLE_ALIAS",id:raw.variables["rgba/"+hex.slice(1).toLowerCase()].id}},scopes:name==="canvas"?["FRAME_FILL","SHAPE_FILL"]:name==="text"?["TEXT_FILL"]:["SHAPE_FILL","STROKE_COLOR"],codeSyntax:syntax("color/"+name)})));
const scopes={"route-stroke":["STROKE_FLOAT"],"ring-stroke":["STROKE_FLOAT"],"detail-stroke":["STROKE_FLOAT"],"capsule-radius":["CORNER_RADIUS"],"pulse-opacity":["OPACITY"]};
// Figma opacity variables store a percentage, unlike normalized Rust opacity.
const measures=Object.entries(manifest.geometryDefaults).map(([name,value])=>[name,name==="pulse-opacity"?value*100:value,scopes[name]||[]]);
const numeric=await createSemanticTokens(g.collection,g.modeIds,measures.map(([name,value,scopes])=>({name:"geometry/"+name,type:"FLOAT",values:{Default:value},scopes,codeSyntax:syntax("geometry/"+name)})));
return {createdNodeIds:[],collections:[p.collection,s.collection,g.collection].map(c=>({id:c.id,name:c.name,mode:c.modes[0]})),variables:Object.fromEntries(Object.entries({...raw.variables,...semantic.variables,...numeric.variables}).map(([name,v])=>[name,v.id]))};

