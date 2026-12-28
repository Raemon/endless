// The bodies of horrors: their skin, their bones, and how each bone moves by what it is for. Nothing here changes what one does.

/* ---- Skin ---- */

/** Wet flesh with a faint edge of light of its own, or it could not be made out against the dark. */
M.fiend = matter('fiend', {
  side: 2, head: 'attribute vec3 color3; attribute float glow; varying vec3 vC,vN,vO; varying float vGl;', vert: 'vC=color3; vGl=glow; vO=position; vN=normalize(mat3(modelMatrix)*objectNormal);',
  fhead: 'varying vec3 vC,vN,vO; varying float vGl;' + TEX,
  surf: /* glsl */`{ n=facing(vN); vec3 b=vec3(0.),b2=b; vec4 t,t2; vec3 on=lying(vO);
    stone(2.,vO+3.1,on,.9,b,t); stone(5.,vO.yxz+1.7,on,2.6,b2,t2);
    alb=vC*(.35+t.a*.9)*(.5+t2.a*.9); n=normalize(n+b*1.1+b2*.6); ao=.55+.5*t.b; gloss=.45+.35*t2.b;
    float edge=pow(1.-max(dot(normalize(cameraPosition-vW),n),0.),mix(2.5,1.8,uNight));
    glow=vC*vGl*mix(1.3,2.2,uNight)+(vC*.35+vec3(.016,.018,.022))*edge*mix(1.,2.4,uNight)*smoothstep(110.,20.,distance(vW,cameraPosition)); }`,
});

/** Every corner belongs to one bone. */
function skinOf(parts) {
  const all = parts.flatMap((p, bone) => p ? [{ ...p, bone }] : []), g = new THREE.BufferGeometry(), corners = all.flatMap(p => Array(p.glow.length).fill(p.bone));
  const joined = k => { const a = new Float32Array(all.reduce((n, p) => n + p[k].length, 0)); let at = 0; for (const p of all) { a.set(p[k], at); at += p[k].length; } return a; };
  for (const [name, k, size] of [['position', 'pos', 3], ['normal', 'nor', 3], ['color3', 'col', 3], ['glow', 'glow', 1]]) g.setAttribute(name, new THREE.BufferAttribute(joined(k), size));
  g.setAttribute('skinIndex', new THREE.BufferAttribute(Uint16Array.from(corners.flatMap(b => [b, 0, 0, 0])), 4));
  g.setAttribute('skinWeight', new THREE.BufferAttribute(Float32Array.from(corners.flatMap(() => [1, 0, 0, 0])), 4));
  g.boundingSphere = new THREE.Sphere(new Vector3(), 20);
  return g;
}

const horrid = keep(14, async seed => {
  const { json, parts } = await Gen.ask('horror', seed);
  return { ...json, geo: skinOf(parts) };
});

function incarnate(j) {
  const m = new THREE.SkinnedMesh(j.geo, M.fiend), bones = j.bones.map(b => { const o = new THREE.Bone(); o.position.set(...b.at); return o; });
  j.bones.forEach((b, i) => (b.p < 0 ? m : bones[b.p]).add(bones[i]));
  m.bind(new THREE.Skeleton(bones, bones.map(() => new Matrix4())), new Matrix4());
  return castsIn(Object.assign(m, { frustumCulled: false, castShadow: true, receiveShadow: true }), 0, 1);
}

/* ---- How it stands at this moment ---- */

function stanceOf(f) {
  const { j, to } = f, t = time + f.wits * 50;
  f.fury = mix(f.fury ?? 0, +HUNTING.has(f.mode), min(1, dt * 5));
  return {
    f, j, t, bones: f.m.skeleton.bones, fury: f.fury, going: min(1, f.sp / 1.2), stride: f.gait * 2 * PI,
    look: to ? clamp(angTo(f.dir, wayFrom(f, to)), -1.3, 1.3) : 0,
    up: to ? clamp(atan2(to.y + 1.4 - f.y - j.tall * .85, max(1, farOff(f, to))), -.9, .9) : 0,
    tic: sin(t * 23) * smooth(.93, 1, sin(t * .9 + sin(t * .37) * 3)) * .5,
  };
}

function writhe(f) {
  const s = stanceOf(f);
  shift(f.m, f.x, f.z);
  f.m.position.y = f.y;
  f.m.rotation.y = f.dir;
  f.j.bones.forEach((b, i) => BENDS[b.role]?.(s.bones[i], b, s, i));
}

/* ---- What moves a bone, by its role and then by the plan of the body ---- */

const byPlan = (table, plan) => table[plan] ?? table.any;

const TRUNKS = {
  Gaunt: s => [.06 + .22 * s.fury, 0],
  Drifter: s => [.12 * s.going, 0],
  Worm: s => [0, .22 * sin(s.stride) * s.going],
  any: () => [0, 0],
};

const SPINES = {
  Worm: ({ t, stride, going }, k) => [.1 * sin(stride - k * .9) * going, .34 * sin(stride - k * .85) * (.25 + going) + .1 * sin(t * .7 - k), 0],
  Gaunt: ({ t, stride, going, fury }, k) => [.1 + .14 * fury + .03 * sin(t * 1.2 - k), .07 * sin(stride) * going, .03 * sin(t * .8 + k)],
  Hound: ({ t, stride, going }, k) => [.14 * sin(stride + k) * going, .07 * sin(stride - k) * going, .04 * sin(t * .9 + k * 2)],
  any: ({ t, stride, going }, k) => [.05 * sin(t * 1.1 + k), .07 * sin(stride - k) * going, .04 * sin(t * .9 + k * 2)],
};

const dragging = ({ t, fury }, side_, swing, k) => [-.75 - .5 * swing - .3 * fury, 0, side_ * (.75 - .3 * swing) + .05 * sin(t + k)];
const ARMS = {
  Heap: dragging,
  Worm: dragging,
  any: ({ t, fury }, side_, swing, k) => [mix(.1 - .35 * swing, -1.35 + .3 * sin(t * 9 + side_ * 2), fury), 0, side_ * (.13 + .15 * fury + .05 * sin(t * .9 + k))],
};

/** How far from hanging straight down a frond grows, and toward which side of `a`. */
const FROND_ROOTS = {
  Drifter: a => [-cos(a) * .25, 0, sin(a) * .25],
  Heap: a => [-cos(a) * 1.25, 0, sin(a) * 1.25],
  Worm: a => [-cos(a) * 1.9, 0, sin(a) * 1.9],
  Hound: a => [1.05, 0, sin(a) * .5],
  any: a => [cos(a) * 1.7, 0, sin(a) * 1.7],
};
const FROND_LIFT = { Drifter: s => .1 * s.going, Heap: () => .18, any: () => 0 };

const BENDS = {
  Trunk(o, b, s) {
    const { j, t, stride, going } = s, bob = j.plan === 'Drifter' ? .08 * sin(t * .8) : abs(sin(stride)) * .03 * going;
    o.position.y = b.at[1] * (1 - (j.plan === 'Gaunt' ? .12 : .06) * s.fury) + j.tall * (bob + .008 * sin(t * 1.4));
    o.rotation.set(...byPlan(TRUNKS, j.plan)(s), .05 * sin(stride) * going + s.tic * .1);
  },

  Spine(o, b, s) { o.rotation.set(...byPlan(SPINES, s.j.plan)(s, b.k)); },

  Head(o, { k, s: off }, { j, t, up, look, tic, fury }) {
    const bowed = j.plan === 'Gaunt' ? .3 * fury + .25 : 0;
    o.rotation.set(.05 * sin(t * 1.3) - up - bowed, look * .8 + off * .35 + .12 * sin(t * .6 + k * 2), tic + .16 * sin(t * .45 + k) + off * .2, 'YXZ');
  },

  Jaw(o, b, { t, fury }) { o.rotation.x = .12 + .08 * sin(t * 2) + .55 * fury * (.7 + .3 * sin(t * 11)); },

  Arm(o, b, s) {
    const swing = sin(s.stride + (b.s > 0 ? PI : 0) + b.k) * s.going;
    o.rotation.set(...byPlan(ARMS, s.j.plan)(s, b.s, swing, b.k));
  },

  Fore(o, b, { j, t, fury }) {
    const curl = j.plan === 'Heap' ? .5 : .45 * fury * (1 + sin(t * 8 + b.s));
    o.rotation.set(-.3 - .125 * sin(t * .8 + b.s) - curl, 0, 0);
  },

  Frond(o, { k, s: a }, s) {
    if (!k) { o.rotation.set(...byPlan(FROND_ROOTS, s.j.plan)(a)); return; }
    o.rotation.set(.2 * sin(s.t * 1.6 - k * .8 + a * 3) + byPlan(FROND_LIFT, s.j.plan)(s), 0, .2 * cos(s.t * 1.3 - k * .7 + a * 5));
  },

  /** And the shin with it. */
  Thigh(o, b, s, i) {
    const { j, f } = s, isBug = j.plan === 'Crawler', [hipX, hipY, hipZ] = b.at, { ahead, lift } = stepOf(b, s);
    const x = hipX + b.s * b.long * (isBug ? .75 + .1 * sin(b.k * 5) : .1), z = hipZ * (isBug ? 1.55 : 1) + ahead;
    hip.set(hipX, hipY, hipZ);
    foot.set(x, groundUnder(f, x, z) + lift - s.bones[b.p].position.y, z);
    kneeWay.set(b.s * (isBug ? .35 : .15), +isBug, isBug ? 0 : j.plan === 'Hound' && hipZ < 0 ? -1 : 1);
    bendLeg(o, s.bones[i + 1], b.long);
  },
};

/* ---- Legs ---- */

const DOWN = new Vector3(0, -1, 0), ON_GROUND = .6;
const hip = new Vector3(), foot = new Vector3(), knee = new Vector3(), kneeWay = new Vector3(), legWay = new Vector3();

/** Where in its stride a foot is: how far ahead of the hip, and how high. */
function stepOf(b, { f, j, going, fury }) {
  const isBug = j.plan === 'Crawler', at = wrapTo(f.gait + (b.s > 0 ? .5 : 0) + b.k * (isBug ? .37 : .5 + .08 * fury), 1);
  const reach_ = min(j.stride * ON_GROUND, b.long * 1.1) * going, swing = (at - ON_GROUND) / (1 - ON_GROUND);
  if (swing < 0) return { ahead: reach_ * (.5 - at / ON_GROUND), lift: 0 };
  return { ahead: reach_ * (smooth(0, 1, swing) - .5), lift: sin(swing * PI) * b.long * .4 * going };
}

/** How high the ground is at a spot in its own space, over where it stands. */
function groundUnder(f, x, z) {
  if (farOff(f, me) > 50) return 0;
  const c = cos(f.dir), s = sin(f.dir);
  return groundH(f.x + c * x + s * z, f.z - s * x + c * z) - f.y;
}

/** Two bones of one length from `hip` to `foot`, the knee toward `kneeWay`. */
function bendLeg(thigh, shin, long) {
  legWay.subVectors(foot, hip);
  const d = min(legWay.length(), long * 1.98);
  legWay.normalize();
  kneeWay.addScaledVector(legWay, -kneeWay.dot(legWay)).normalize();
  knee.copy(hip).addScaledVector(legWay, d / 2).addScaledVector(kneeWay, sqrt(long * long - d * d / 4));
  foot.copy(hip).addScaledVector(legWay, d);
  hang(thigh, hip, knee);
  hang(shin, knee, foot);
}

function hang(bone, from, to) {
  bone.position.copy(from);
  bone.quaternion.setFromUnitVectors(DOWN, v4.subVectors(to, from).normalize());
}
