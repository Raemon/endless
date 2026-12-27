// The haunted wood, in worlds that have one: how far it has crept, how dark and how corrupted a spot is, and how that looks. Where it stands is the generator's to say (gen/src/haunt.rs),
// which plants it too. `woodIn`, `gladeAt` and `gloomAt` are written out three times, there, here and for the shaders: change them together. In a world without one, `wood` is null and nothing here does anything.

/** Its heart, the numbers its outline goes by, and the region whose trees it has. */
let wood = null;
U.uHaunt = { value: new Vector4() }; U.uRotten = F(1);
/** How far it reaches at a time, in metres from its heart, and over how many metres in from the edge it goes from sound to rotten. Both go by nothing but the day, so all who walk the same world see the same wood. */
const FURTHEST = 700, lived = d => max(0, d - .12), reachOf = d => wood.r + FURTHEST * (1 - exp(-lived(d) / 12)), spanOf = d => mix(210, 110, 1 - exp(-lived(d) / 4));
/** Metres in from its edge; less than nothing outside. */
const woodIn = (x, z, d = day) => { const u = x - wood.x, v = z - wood.z, p = wood.phase; return reachOf(d) + 26 * sin(u / 47 + p) * cos(v / 59 + p * 1.3) + 14 * sin((u + v) / 23 + p * 2.1) - hypot(u, v); };
const gladeAt = (x, z) => { const u = x - wood.x, v = z - wood.z, p = wood.phase; return smooth(.7, .86, sin(u / 29 + p) * sin(v / 34 + p * 1.7)) * smooth(30, 60, hypot(u, v)); };
/** How much of the daylight the crowns keep out, and how corrupted the ground is: each from 0 to 1. */
const gloomAt = (x, z, d = day) => wood ? smooth(25, 80, woodIn(x, z, d)) * (1 - gladeAt(x, z)) : 0, rotAt = (x, z, d = day) => wood ? smooth(0, spanOf(d), woodIn(x, z, d)) : 0;
const nightAt = d => { const t = wrapTo(d, 1), a = t < .66 ? t / .66 * PI : PI + (t - .66) / .34 * PI, y = .9 * sin(a); return 1 - smooth(-.24, .02, y / hypot(cos(a), y, .45)); };
/** How much light people and fires give a spot. */
const lampAt = (x, z) => { let k = 0; for (const s of sites.values()) if (s.lights && hypot(s.x - x, s.z - z) < s.r + 40) for (const l of s.lights) if (!l.off) k = max(k, 1 - smooth(l[4] * .45, l[4] * 1.1, hypot(l[0] - x, l[2] - z))); for (const f of fires) k = max(k, f.heat * (1 - smooth(8, 18, hypot(f.x - x, f.z - z)))); return k; };
/** How dark it is at a place and time, 0 to 1: by night, or under the crowns, but not by a lamp. What comes out of the dark, and what it dares, goes by this alone. */
const darkAt = (x, z, d = day) => max(nightAt(d), gloomAt(x, z, d)) * (1 - lampAt(x, z));

/* ---- How it looks. Every material that `matter` or `dress` makes is passed through `rotten` before it is compiled ---- */
const HAUNT = /* glsl */`uniform vec4 uHaunt; uniform float uRotten; float open_=0.;
float woodIn(vec2 p){ vec2 q=p-uHaunt.xy; float a=uHaunt.w; return uHaunt.z+26.*sin(q.x/47.+a)*cos(q.y/59.+a*1.3)+14.*sin((q.x+q.y)/23.+a*2.1)-length(q); }
float gladeAt(vec2 p){ vec2 q=p-uHaunt.xy; float a=uHaunt.w; return smoothstep(.7,.86,sin(q.x/29.+a)*sin(q.y/34.+a*1.7))*smoothstep(30.,60.,length(q)); }
float gloomAt(vec2 p){ return smoothstep(25.,80.,woodIn(p))*(1.-gladeAt(p))*(1.-open_); } float rotAt(vec2 p){ return smoothstep(0.,uRotten,woodIn(p)); }
`;
const swap = (s, a, b) => { if (!s.includes(a)) throw new Error('haunt.js no longer fits its shader: ' + a); return s.replace(a, () => b); };
/** What becomes of a surface where the ground is corrupted. `veins` run through whatever stands or lies there. */
const ROT = (veins, most = 1) => /* glsl */`{ float k=rotAt(vW.xz); if(k>0.){ vec2 p=vW.xz+mod(uOrg,3072.)+vW.y*vec2(.7,.45); float patchy=fb(p*.13),q=smoothstep(0.,.3,k*1.5-patchy)*${most.toFixed(2)}; float grey=dot(alb,vec3(.3,.59,.11)); alb=mix(alb,grey*vec3(.27,.245,.25)+vec3(.0035,.002,.003),q);
  ${veins ? `float D=distance(vW,cameraPosition); if(D<60.){ float ridge=abs(vn(p*.62+patchy*2.5)-.5),fine=abs(vn(p*1.9+patchy*4.)-.5); float broken=smoothstep(.35,.75,vn(p*3.3+7.)); float line=max(smoothstep(.022,.0,ridge),.7*smoothstep(.03,.0,fine))*smoothstep(.3,.8,k)*q*smoothstep(60.,20.,D); alb=mix(alb,vec3(.03,.002,.003),line*.9); glow+=vec3(.03,.0012,.002)*line*broken*mix(1.,.4,uNight)*(.55+.45*sin(uTime*1.7+patchy*23.)); gloss=max(gloss,.6*line); }` : ''} } }`;
const ROTS = { land: ROT(true), rock: ROT(true, .75), block: ROT(true, .7), wall: ROT(true, .7), grass: ROT(false), far: 'open_=.75*smoothstep(.25,.8,vP.y); ' + ROT(false, .95),
  leaf: 'if(vU.x>=0.&&h21(floor(vO.xz*2.7)+floor(vO.y*2.1)*7.3+vOwn.x*91.)<rotAt(vW.xz)*.6) discard; open_=.8*smoothstep(4.,13.,vO.y); glow*=1.-.95*rotAt(vW.xz); ' + ROT(true, .95).replace('glow+=', 'if(vU.x<0.) glow+=') };
/** Trunks lean and writhe the further in they stand. */
const TWIST = '{ float bad=rotAt(ip.xz); if(bad>0.&&own.w>-.5){ float u=q.y*sqrt(s2); w.xz+=vec2(sin(u*.62+r*40.)-sin(r*40.),cos(u*.51+r*70.)-cos(r*70.))*bad*.7*smoothstep(0.,5.,u); } }', SWAYED = 'transformed=q+transpose(im)*w/s2;';
function rotten(s, key) {
  if (!wood) return; let v = s.vertexShader, f = s.fragmentShader; Object.assign(s.uniforms, { uHaunt: U.uHaunt, uRotten: U.uRotten });
  if (key === 'leaf') v = swap(v, SWAYED, TWIST + SWAYED).replace('varying vec3 vW;', 'varying vec3 vW; ' + HAUNT); s.vertexShader = v; if (key === 'leafShadow') { s.vertexShader = HAUNT + swap(v, SWAYED, TWIST + SWAYED); return; }
  f = swap(f, '/* the colour of a great deal of air', HAUNT + '/* the colour of a great deal of air'); // under the crowns there is little light, and a pale damp in the air that whatever stands there shows black against
  f = swap(f, 'c=c*e+hz*(1.-e);', 'float shut=gloomAt(w.xz); float thick=1.-exp(-l*.026*shut); c=c*e*(1.-thick)+vec3(.021,.027,.027)*mix(1.,.34,uNight)*thick+hz*(1.-e)*(1.-.94*shut);'); f = swap(f, 'c=mix(c,uSkyH*.72', 'm*=1.-.8*shut; c=mix(c,uSkyH*.72');
  f = swap(f, 'vec3 sun=uLit*s;', 'float shut=gloomAt(vW.xz); vec3 sun=uLit*s*(1.-.95*shut);'); f = swap(f, 'vec3 c=alb*(sun*max(nl,0.)+amb*ao);', 'amb*=1.-shut*mix(.74,.1,uNight); vec3 c=alb*(sun*max(nl,0.)+amb*ao);');
  if (ROTS[key]) f = swap(f, 'gl_FragColor=vec4(max(through(lit(', ROTS[key] + '\ngl_FragColor=vec4(max(through(lit('); s.fragmentShader = f;
}
M.leafShadow.onBeforeCompile = s => rotten(s, 'leafShadow');

/* ---- What grows in corrupted ground: the same things in the same spots for everyone, coming up as the ground goes bad ---- */
M.growth = made('growth', 2, '.8', '1.2'); const GAP = 5.5, SIGHT = 58, growths = []; let grownAt = '';
async function growing() { for (let k = 0; k < SHARED.GROWTHS * 2; k++) { const { mesh } = await Gen.ask('growth', k % SHARED.GROWTHS, k), m = new THREE.InstancedMesh(madeGeom(mesh), M.growth, 90); m.frustumCulled = false; m.castShadow = m.receiveShadow = true; castsIn(m, 0); m.count = 0; m.visible = false; scene.add(m); growths.push(m); } grownAt = ''; }
/** Puts them out about the walker again, whenever they have gone some way or the wood has. */
function comeUp() {
  const at = [round(me.x / 4), round(me.z / 4), round(reachOf(day)), org.x, org.z, nodes.size].join(); if (at === grownAt || !growths.length) return; grownAt = at; for (const m of growths) m.count = 0; const near = woodIn(me.x, me.z) > -SIGHT - 40;
  if (near) for (let i = floor((me.x - SIGHT) / GAP); i * GAP < me.x + SIGHT; i++) for (let j = floor((me.z - SIGHT) / GAP); j * GAP < me.z + SIGHT; j++) {
    const h = hash2(i * 7 + 1, j * 13 + 5), x = (i + hash2(i, j + 77)) * GAP, z = (j + hash2(i + 77, j)) * GAP, off = hypot(x - me.x, z - me.z), due = rotAt(x, z) * .42 - h; if (due <= 0 || off > SIGHT) continue; const q = spotAt(x, z); if (q.h < q.level + .2 || q.slope > .9) continue; let clear = true; for (const s of sites.values()) if (s.r && hypot(s.x - x, s.z - z) < s.r + 1) clear = false; if (!clear) continue;
    const m = growths[floor(hash2(i + 9, j + 31) * growths.length)], n = m.count; if (n >= 90) continue; const size = (.55 + 1.5 * hash2(i + 5, j + 3) ** 2) * smooth(0, .12, due) * smooth(SIGHT, SIGHT - 12, off); m.count++; m.setMatrixAt(n, m4.compose(v4.set(x - org.x, q.h - .04, z - org.z), q4.setFromEuler(e4.set(q.dx * .5, h * 40, -q.dz * .5)), s4.setScalar(size)));
  }
  for (const m of growths) { m.visible = m.count > 0; m.instanceMatrix.needsUpdate = true; }
}

/* ---- The wood creeps. The generator is told in steps how far it has come, and each time the squares its edge has crossed are planted again: saplings come up, and grow ---- */
const STEP = 6, creeping = every(1); let told = 0, replanting = 0;
/** The furthest whole step it has come by a time. */
const steps = d => floor(reachOf(d) / STEP) * STEP;
function tellReach(r) { told = r; Gen.tell('haunted', wood.x, wood.z, r, wood.phase, wood.i, wood.j); }
function creep() {
  if (!creeping()) return; const r = steps(day), was = told; if (r === told) return; tellReach(r); const from = min(was, r) - 110, to = max(was, r) + 45;
  for (const n of nodes.values()) { if (!n.g || n.l > 4) continue; const s = side(n.l), dx = max(n.x * s - wood.x, 0, wood.x - (n.x + 1) * s), dz = max(n.z * s - wood.z, 0, wood.z - (n.z + 1) * s), far = hypot(max(abs(n.x * s - wood.x), abs((n.x + 1) * s - wood.x)), max(abs(n.z * s - wood.z), abs((n.z + 1) * s - wood.z))); if (hypot(dx, dz) < to && far > from) n.stale = true; }
}
/** Plants one stale square again, the nearest first. What stood there stays until all that will stand there is ready, so nothing blinks. */
async function replant() {
  if (replanting > 1) return; let n = null, best = 1e9; for (const q of nodes.values()) if (q.stale && q.g && !q.busy) { const d = away(q.l, q.x, q.z) + q.l * 40; if (d < best) { best = d; n = q; } } if (!n) return;
  n.stale = false; replanting++; const s = side(n.l), k = nid(n.l, n.x, n.z), r = await here(Gen.ask('chunk', n.x, n.z, s, CELLS, n.l)), used = [];
  for (const d of r.stands) { const q = kindOf(d.i, d.j, d.slot, d.one); q.uses++; used.push(q); await q.ready; if (n.l) { if (!q.pic) await posed(q); } else if (q.slot < 5) await sheets.of(q.i, q.j, q.slot, q.kin, true).ready; }
  replanting--; if (nodes.get(k) === n && n.g) { for (const q of n.in) { q.v.of.delete(q); q.v.due = true; } const { uses, worn } = n; Object.assign(n, { in: [], uses: [], worn: [], stands: r.stands }); lies[n.l].get(lieAt(n.x, n.z)).lie = r.lie; plant(n); for (const q of uses) { q.uses--; if (!n.l) q.near--; } for (const e of worn) e.uses--; if (!n.l) trunkDue = true; }
  for (const q of used) q.uses--;
}
onLeaving(() => { replanting = 0; grownAt = ''; });

/* ---- Every frame ---- */
/** Before the light is worked out for a frame: where the wood is now. */
let gloom = 0;
function brood() {
  if (!wood) return; U.uHaunt.value.set(wood.x - org.x, wood.z - org.z, reachOf(day), wood.phase); U.uRotten.value = spanOf(day); if (!moodNow) return;
  // an eye gets used to the dark, but never quite; and what colour there was goes
  gloom = mix(gloom, gloomAt(me.x, me.z), 1 - exp(-dt * .8)); const day_ = 1 - U.uNight.value, rot = rotAt(me.x, me.z), { ex, tint } = Film.uC; ex.value *= 1 + gloom * .9 * day_; tint.value.x *= 1 + .05 * rot; tint.value.y *= 1 - .05 * rot; U.uFog.value *= 1 + 2.5 * max(gloom, U.uNight.value * .6); U.uSkyH.value.multiplyScalar(1 - .35 * U.uNight.value); W.mist = max(W.mist, .22 * smooth(-60, 40, woodIn(me.x, me.z)));
  creep(); replant(); comeUp(); whispers();
}
/** Nobody hears anything there that they could be sure of. */
const whispering = every(6, 9);
function whispers() { if (!playing || !whispering()) return; whispering.after(4 + random() * 11); const k = max(rotAt(me.x, me.z), U.uNight.value * .4); if (random() > k) return; const n = floor(random() * 4); if (!n) Snd.puff(70, .2 * k, 3.5, 2, 48); else if (n === 1) for (let i = 0; i < 3; i++) later(i * .17 + random() * .1, () => Snd.puff(2300 + random() * 900, .03 * k, .05, 9)); else if (n === 2) { Snd.note(-9, .05 * k, random() * 2 - 1, 2); Snd.note(-9, .05 * k, 0, 2, .2, 58.3); } else Snd.puff(420, .05 * k, 1.8, 6, 260); }
/** Finds the coast and the wood, and lets the generator know, before anything is asked about the land. Gives where one starts. */
async function haunt(d) { const c = Gen.now.coast(); wood = c.wood; tellReach(steps(d)); U.uHaunt.value.set(wood.x, wood.z, reachOf(d), wood.phase); growing(); return c; }
