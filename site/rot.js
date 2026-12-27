// How the haunted wood looks. Every material passes through `rotten` before it is compiled; where nothing is haunted, as it was.
const inGlsl = Object.fromEntries(Object.entries(WOOD).map(([name, v]) => [name, v.toFixed(3)]));

Object.assign(U, { uHaunt: { value: new Vector4() }, uRotten: F(1), uCrowns: F(null) });

/** The sums of haunt.js. `open_` is how much sky a spot high in a crown still has. */
const HAUNT = (w => /* glsl */`
uniform vec4 uHaunt; uniform float uRotten; uniform sampler2D uCrowns; float open_=0.;
float woodIn(vec2 p){ vec2 q=p-uHaunt.xy; float a=uHaunt.w;
  float bays=${w.BAY}*sin(q.x/${w.BAY_U}+a)*cos(q.y/${w.BAY_V}+a*${w.BAY_TURN});
  float ripples=${w.RIPPLE}*sin((q.x+q.y)/${w.RIPPLE_UV}+a*${w.RIPPLE_TURN});
  return uHaunt.z+bays+ripples-length(q); }
float gladeAt(vec2 p){ vec2 q=p-uHaunt.xy; float a=uHaunt.w;
  float open=sin(q.x/${w.GLADE_U}+a)*sin(q.y/${w.GLADE_V}+a*${w.GLADE_TURN});
  return smoothstep(${w.GLADE_FROM},${w.GLADE_FULL},open)*smoothstep(${w.HEART_FROM},${w.HEART_FULL},length(q)); }
float crownsAt(vec2 p){ return textureLod(uCrowns,(p-uHaunt.xy)/${w.BREADTH}+.5,0.).r; }
float gloomAt(vec2 p){ return smoothstep(${w.SHADE_FROM},${w.SHADE_FULL},woodIn(p))*(1.-gladeAt(p))*crownsAt(p)*(1.-open_); }
float rotAt(vec2 p){ return smoothstep(0.,uRotten,woodIn(p)); }
`)(inGlsl);

function paintCrowns() {
  const t = U.uCrowns.value = new THREE.DataTexture(wood.map, WOOD.CROWNS, WOOD.CROWNS, THREE.RedFormat);
  t.minFilter = t.magFilter = THREE.LinearFilter;
  t.unpackAlignment = 1;
  t.needsUpdate = true;
}

function placeInShaders() {
  U.uHaunt.value.set(wood.x - org.x, wood.z - org.z, reachOf(day), wood.phase);
  U.uRotten.value = rotSpan(day);
}

/* ---- Changing a shader ---- */

function swap(text, from, to) {
  if (!text.includes(from)) throw new Error('rot.js no longer fits its shader: ' + from);
  return text.replace(from, () => to);
}
const before = (from, extra) => [from, extra + from];
const after = (from, extra) => [from, from + extra];
const changed_ = (text, changes) => changes.reduce((t, [from, to]) => swap(t, from, to), text);

/* ---- Light and air under the crowns ---- */

/** Pale and damp, so that trunks and bodies stand dark against it, by night as well. */
const DAMP = 'vec3(.021,.027,.027)*mix(1.,1.15,uNight)';

const AIR_INSIDE = [
  before('/* the colour of a great deal of air', HAUNT),
  ['c=c*e+hz*(1.-e);', `float shut=gloomAt(w.xz),thick=1.-exp(-l*mix(.026,.032,uNight)*shut); c=c*e*(1.-thick)+${DAMP}*thick+hz*(1.-e)*(1.-.94*shut);`],
  before('c=mix(c,uSkyH*.72', 'm*=1.-.8*shut; '),
];
const LIGHT_INSIDE = [
  ['vec3 sun=uLit*s;', 'float shut=gloomAt(vW.xz); vec3 sun=uLit*s*(1.-.95*shut);'],
  before('vec3 c=alb*(sun*max(nl,0.)+amb*ao);', 'amb*=1.-shut*mix(.74,.1,uNight); '),
];

/* ---- Corruption ---- */

/** Colour goes, in patches, until all is ash. `most` is how much of it can. */
const ashen = most => /* glsl */`
  vec2 p=vW.xz+mod(uOrg,3072.)+vW.y*vec2(.7,.45);
  float patchy=fb(p*.13),q=smoothstep(0.,.3,k*1.5-patchy)*${most.toFixed(2)},grey=dot(alb,vec3(.3,.59,.11));
  alb=mix(alb,grey*vec3(.27,.245,.25)+vec3(.0035,.002,.003),q);`;

const VEINED = /* glsl */`
  float D=distance(vW,cameraPosition);
  if(D<60.){
    float ridge=abs(vn(p*.62+patchy*2.5)-.5),fine=abs(vn(p*1.9+patchy*4.)-.5),broken=smoothstep(.35,.75,vn(p*3.3+7.));
    float line=max(smoothstep(.022,0.,ridge),.7*smoothstep(.03,0.,fine))*smoothstep(.3,.8,k)*q*smoothstep(60.,20.,D);
    float beat=.55+.45*sin(uTime*1.7+patchy*23.);
    alb=mix(alb,vec3(.03,.002,.003),line*.9); gloss=max(gloss,.6*line);
    glow+=vec3(.03,.0012,.002)*line*broken*beat*mix(1.,.4,uNight); }`;

const spoilt = (most, extra = '') => `{ float k=rotAt(vW.xz); if(k>0.){ ${ashen(most)} ${extra} } }`;

/** From underneath a crown is black; from outside it has the sky on it. */
const skyOn = height => `open_=.8*${height}*smoothstep(-.5,-.12,(cameraPosition.y-vW.y)/max(distance(cameraPosition,vW),1.));`;

/** Nothing that shines by itself may outshine eyes. */
const PUT_OUT = 'glow*=1.-.98*smoothstep(0.,60.,woodIn(vW.xz));';

const SPOILS = {
  land: spoilt(1, VEINED), rock: spoilt(.75, VEINED), block: spoilt(.7, VEINED), wall: spoilt(.7, VEINED), grass: spoilt(1),
  leaf: PUT_OUT + skyOn('smoothstep(4.,13.,vO.y)') + spoilt(.95, `if(vU.x<0.){ ${VEINED} }`),
  far: skyOn('smoothstep(.25,.8,vP.y)') + spoilt(.95),
};
const spoil = key => SPOILS[key] ? [before('gl_FragColor=vec4(max(through(lit(', SPOILS[key] + '\n')] : [];

/* ---- Trees ---- */

/** Eaten away in rounded bites, from more of the leaves the further in. */
const EATEN = ['float a=(t.b-.42)/max(fwidth(t.b),.0001)+.5;', 'float left=t.b-.42-.7*smoothstep(-.06,.1,rotAt(vW.xz)*.66-vn(vU*52.+vOwn.x*37.)); float a=left/max(fwidth(left),.0001)+.5;'];

/** Trunks lean and writhe the further in they stand. */
const TWIST = before('transformed=q+transpose(im)*w/s2;', /* glsl */`{ float bad=rotAt(ip.xz); if(bad>0.&&own.w>-.5){ float u=q.y*sqrt(s2);
  w.xz+=vec2(sin(u*.62+r*40.)-sin(r*40.),cos(u*.51+r*70.)-cos(r*70.))*bad*.7*smoothstep(0.,5.,u); } }`);

/* ---- Water ---- */

const POND = [
  after('float sh=1.-clouds(vW.xz)*.75;', ' float under=gloomAt(vW.xz); sh*=1.-.95*under;'),
  ['uWater*(uAmbU*.55+uLit*sh*.34)', 'uWater*(uAmbU*.55*(1.-.8*under)+uLit*sh*.34)'],
  ['mix(deep,mirror(r,v,l),fr)', 'mix(deep,mirror(r,v,l)*(1.-.8*under),fr)'],
];

/* ---- All together ---- */

function rotten(s, key) {
  if (!wood) return;
  Object.assign(s.uniforms, { uHaunt: U.uHaunt, uRotten: U.uRotten, uCrowns: U.uCrowns });
  if (key === 'leaf') s.vertexShader = changed_(s.vertexShader, [after('varying vec3 vW;', HAUNT), TWIST]);
  s.fragmentShader = changed_(s.fragmentShader, [...AIR_INSIDE, ...key === 'water' ? POND : LIGHT_INSIDE, ...key === 'leaf' ? [EATEN] : [], ...spoil(key)]);
}

waterMat.onBeforeCompile = s => rotten(s, 'water');
M.leafShadow.onBeforeCompile = s => { if (wood) s.vertexShader = HAUNT + changed_(s.vertexShader, [TWIST]); };
