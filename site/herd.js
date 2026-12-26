// Drawing animals: every one of a kind at once, piece by piece, each with a build, a coat and horns of its own.

/** Coats are grown where they are drawn: `coat` says which pattern, how fine and how strong, and a random number; `mark` its colour, and how dark the animal is.
   The patterns are cells or waves in the body's own space, so no two animals ever wear the same. */
M.hide = matter('hide', {
  head: 'attribute vec3 color3; attribute float glow; attribute vec4 coat,mark; varying vec3 vC,vN,vO; varying float vGl; varying vec4 vCoat,vMark;',
  vert: 'vC=color3; vGl=glow; vO=position; vCoat=coat; vMark=mark; vN=normalize(mat3(instanceMatrix)*normal);',
  fhead: `varying vec3 vC,vN,vO; varying float vGl; varying vec4 vCoat,vMark; ${TEX}
  vec3 spot3(vec3 i){ return fract(sin(vec3(dot(i,vec3(127.1,311.7,74.7)),dot(i,vec3(269.5,183.3,246.1)),dot(i,vec3(113.5,271.9,124.6))))*43758.5); }
  /* distance to the nearest and the next of a scatter of points */
  vec2 cells(vec3 p){ vec3 i=floor(p-.5); vec2 d=vec2(9.); for(int k=0;k<8;k++){ vec3 g=i+vec3(float(k&1),float(k>>1&1),float(k>>2)); vec3 r=g+.15+.7*spot3(g)-p; float q=dot(r,r); if(q<d.x) d=vec2(q,d.x); else d.y=min(d.y,q); } return sqrt(d); }
  float pattern(vec3 p,float kind,float seed){ p+=seed*vec3(3.1,7.7,5.3); float w=vn(p.xz*4.+seed*30.)+vn(p.zy*5.+9.); if(kind<.5) return .35*smoothstep(.9,1.3,w);
    if(kind<1.5) return smoothstep(-.1,.25,sin(p.z*30.+w*5.+abs(p.x)*9.+vn(p.zy*13.)*2.)-.15); if(kind<2.5) return smoothstep(.36,.26,cells(p*11.).x*(.8+.35*w)); if(kind<3.5){ vec2 c=cells(p*6.5); return 1.-smoothstep(.07,.16,c.y-c.x+.06*(w-1.)); }
    if(kind<4.5) return smoothstep(1.02,1.1,w+.6*vn(p.zx*2.3+3.)-.25); if(kind<5.5){ float r=cells(p*8.).x*(.85+.3*w); return smoothstep(.42,.36,r)*smoothstep(.14,.22,r); } return smoothstep(.7,.95,.5+.5*sin(p.z*9.+seed*40.)+.4*(w-1.)); }`,
  surf: /* glsl */`{ n=normalize(vN); if(!gl_FrontFacing&&dot(n,vW-cameraPosition)>0.) n=-n; vec3 b=vec3(0.); vec4 t; vec3 on=abs(normalize(cross(dFdx(vO),dFdy(vO)))); stone(0.,vO+vCoat.w*7.,on,2.3,b,t); float fur=smoothstep(.02,.3,vGl); float k=pattern(vO*vec3(1.,1.,1.)/vCoat.y,vCoat.x,vCoat.w)*vCoat.z*vGl; if(vCoat.x>5.5) k=max(k,0.);
    alb=mix(vC*vMark.w,vMark.rgb,clamp(k,0.,1.)); alb*=mix(1.,.55+t.a*.95,fur); float ridge=smoothstep(.75,.95,n.y)*fur; alb*=1.-.22*ridge; n=normalize(n+b*.6*fur); float D=distance(vW,cameraPosition); if(D<14.&&fur>0.){ float h=vn(vec2(dot(vO,vec3(90.,30.,20.)),dot(vO,vec3(9.,60.,24.)))*vec2(1.6,.5)); alb*=mix(1.,.72+.56*h,smoothstep(14.,4.,D)*fur); }
    ao=.65+.35*t.b; thin=0.; gloss=mix(.35,.08,fur)+uWet*.4; vec3 v=normalize(cameraPosition-vW); alb*=1.+.5*pow(1.-max(dot(v,n),0.),3.)*fur; alb*=1.-uWet*.25; alb=mix(alb,vec3(.8,.85,.9),uFrost*.6*smoothstep(.5,.85,n.y)*fur); }`,
});

/** How one animal differs from its kind. A few are young: small, long in the leg, big in the head, and without horns. */
function oneAnimal(f, i) {
  const r = (a, b) => a + (b - a) * random(), young = i > 1 && random() < .25, male = random() < .5, age = young ? r(.5, .66) : male ? r(.98, 1.14) : r(.88, 1);
  return { k: age, wide: r(.88, 1.12) * (young ? .9 : 1), deep: r(.92, 1.08), long: r(.95, 1.05), head: r(.94, 1.06) * (young ? 1.22 : 1), leg: r(.94, 1.06) * (young ? 1.16 : 1), stout: r(.88, 1.14) * (young ? .85 : 1), horn: young ? r(.05, .3) : male || f.horned > 1 ? r(.72, 1.2) : .001, coat: [f.coat[0], f.coat[1] * r(.9, 1.12), f.coat[2] * r(.65, 1.1), Math.fround(random())], shade: r(.78, 1.2), tone: r(-.07, .07) };
}
/* Each kind in sight has one instanced mesh for each of its five pieces. They are filled again every frame, from what `move` in life.js worked out. */
const kindsSeen = new Set();
function troupe(f, n) {
  if (f.troupe && f.troupe.room >= n) return f.troupe; disband(f); kindsSeen.add(f); const room = max(12, ceil(n * 1.4));
  f.troupe = { room, f, meshes: f.geo.map((geo, p) => { if (!geo) return null; const each = room * (p === 1 || p === 2 ? f.hips.length : 1), g = twin(geo); for (const a of ['coat', 'mark']) g.setAttribute(a, new THREE.InstancedBufferAttribute(new Float32Array(each * 4), 4)); const m = new THREE.InstancedMesh(g, M.hide, each); m.frustumCulled = false; castsIn(m, 0, 1).castShadow = m.receiveShadow = true; scene.add(still(m)); return m; }) }; return f.troupe;
}
const disband = f => { kindsSeen.delete(f); if (!f.troupe) return; for (const m of f.troupe.meshes) if (m) { m.removeFromParent(); retire(m.geometry, 'coat', 'mark'); m.dispose(); } f.troupe = null; };
function drawHerds() {
  for (const f of kindsSeen) f.shown.length = 0;
  for (const b of beasts) { if (hypot(b.x - me.x, b.z - me.z) > 380) continue; b.g.updateMatrixWorld(true); kindsSeen.add(b.f); (b.f.shown ||= []).push(b); }
  for (const f of kindsSeen) if (f.shown.length) fillIn(f, troupe(f, f.shown.length)); else disband(f);
}
function fillIn(f, t) {
  for (let p = 0; p < 5; p++) {
    const m = t.meshes[p]; if (!m) continue; const a = m.instanceMatrix.array, { coat, mark } = m.geometry.attributes; let n = 0, fresh = false;
    for (const b of f.shown) for (const o of b.pieces[p]) { a.set(o.matrixWorld.elements, n * 16); if (coat.array[n * 4 + 3] !== b.own.coat[3]) { fresh = true; coat.array.set(b.own.coat, n * 4); const s = b.own; mark.array.set([f.mark[0] * (1 + s.tone), f.mark[1], f.mark[2] * (1 - s.tone), s.shade], n * 4); } n++; }
    m.count = n; m.visible = n > 0; m.instanceMatrix.needsUpdate = true; if (fresh) coat.needsUpdate = mark.needsUpdate = true;
  }
}
