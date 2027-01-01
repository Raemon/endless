// The game: beginning, going somewhere else, and what happens in each frame, in order.

/* ---- Coming to a place ---- */
let travelling = false;
const fade = (on, colour, secs = .45) => { const f = $('fade').style; f.transition = `opacity ${secs}s`; if (colour) f.background = colour; f.opacity = on ? 1 : 0; };
/** Whether there is ground to stand on and something to see close about. The rest comes behind the veil. */
function isReady() {
  if (!Rocks.ready() || !patchAt || bareSites < 20) return false; const a = floor(me.x / CH - .5), b = floor(me.z / CH - .5);
  for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) if (away(0, a + i, b + j) < 30 && !nodes.get(nid(0, a + i, b + j))?.g) return false; return true;
}
/** Sets them down where perhaps nothing is yet, and waits until there is something to stand on and see. */
async function arrive(x, y, z) {
  place(x, y, z); rebase(x, z); readMood(true); Veil.fall();
  for (let i = 0; i < 1400; i++) { stream(true); Rocks.stream(true); patch(); siting.now(); siteStream(); if (isReady()) break; await wait(12); } // what is missing is looked for before anyone is asked whether anything is
  survey(); settle(true); Veil.fall(); layAgain();
}
const NEAR_BY = 700; // metres: coming back to a spot no further off than this, the country about it is mostly there still
/** To somewhere pleasant near a spot; or, coming back from a fall, to that very spot. */
const fadeToSky = () => fade(true, '#' + U.uSkyH.value.clone().convertLinearToSRGB().getHexString());
async function travel(x, z, back) {
  if (travelling) return; travelling = true; if (!back) { fadeToSky(); Snd.puff(300, .25, 1.2, 1, 2400); }
  const [q] = await Promise.all([Gen.ask('landing', x, z, back ? 0 : 60), back || wait(480)]); leave(hypot(q.x - me.x, q.z - me.z) < NEAR_BY); me.ride = null; me.sit = 0; await arrive(q.x, q.y + .1, q.z); fade(false); travelling = false; if (!back) Snd.chord(-3);
}

/* ---- Frame ---- */
let playing = false, paused = false, last = 0, slow = 0, frames = 0; const saving = every(4, 5);
const IDLE = { forward: 0, right: 0, run: false, jump: false, crouch: false, pressed: { jump: false, crouch: false, letGo: false, hands: [false, false] } };
/** The field of view, wider by so much than the one `size` sets. */
const lensOf = k => Math.atan(Math.tan(lens * PI / 360) * k) * 360 / PI;
function tick(d) {
  if (paused) { hold(); return; }
  dt = d; time += dt; U.uTime.value = time % 3600; catchUp();
  if (playing && !bird && !travelling) stride(); else if (!travelling) body.advance(IDLE, dt, cam.aspect, true); settle(); lampLight(); if (abs(me.x - org.x) > 1500 || abs(me.z - org.z) > 1500) rebase(me.x, me.z, true);
  stream(); Rocks.stream(); patch(); siteStream(); gatherTrunks(); U.uMe.value.set(me.x - org.x, me.y, me.z - org.z); readMood(); cam.getWorldDirection(dir); light_(); Veil.lift(); weather(); brood(); haunted(); rememberGround(); if (playing) { animals(); stones(); errands(); } birds();
  passing(); ripple(); seeFriends(); quake = max(0, quake - dt * 1.2); me.low = mix(me.low || 0, me.sit ? .75 : 0, 1 - exp(-dt * 5)); if (me.sit) me.sit = min(1, me.sit + dt * .8);
  seeOut(); if (held) { held.visible = !bird && limb.mode === 'loco'; if (pulse && inHand() === SLOW) held.rotation.z += dt * 4; } holdParcel(); grips();
  if (playing) { places(); look(); if (saving()) save(); }
}
/** Puts the eye where the climber's is; or flies the glider, and puts it behind that. */
function seeOut() {
  const st = calm ? 0 : 1, C = body.view.camera; let cx = C.position.x - org.x, cy = C.position.y - me.low, czz = C.position.z - org.z, yaw = C.rotation.y;
  if (bird) { const b = bird; b.t += dt; b.yaw = me.yaw; const gh = max(farH(b.x, b.z), waterH(b.x, b.z)); b.y = mix(b.y, max(gh + 26, me.y + 16), dt * .9); b.x += -sin(b.yaw) * 30 * dt; b.z += -cos(b.yaw) * 30 * dt; shift(b.m, b.x, b.z); b.m.position.y = b.y; b.m.rotation.y = b.yaw + PI; const k = b.t > 13 ? smooth(14.2, 13, b.t) : smooth(0, 1.6, b.t); cx = mix(cx, b.x - org.x + sin(b.yaw) * 3.4, k); czz = mix(czz, b.z - org.z + cos(b.yaw) * 3.4, k); cy = mix(cy, b.y + 1.1, k); if (b.t > 14.2 && b.t < 90 || b.t > 100.2) { drop(b.m); bird = null; } else if (b.t >= 99 && b.t < 99.2 && !b.back) { b.back = 1; b.t = 13; } }
  cam.position.set(cx, cy, czz); cam.rotation.set(C.rotation.x + quake * st * sin(time * 47) * .008, yaw, C.rotation.z + quake * st * sin(time * 39) * .008); body.body.visible = playing && me.low < .2;
  Film.uC.under.value = +(waterH(cx + org.x, czz + org.z) > cy);
  for (const o of skins) o.layers.mask = o.material === body.figure.body.hiddenMat ? 6 : SEEN | 6; // what their own eyes do not see of them still throws a shadow
  const wide = lensOf(st ? body.widening : 1); body.lens = wide; if (abs(wide - cam.fov) > .01) { cam.fov = wide; cam.updateProjectionMatrix(); }
  cam.updateMatrixWorld();
}
/** While time stands still nothing moves, but what a change of settings calls for is fetched and lit. */
function hold() { dt = 0; stream(true); patch(); siteStream(); settle(true); light_(); brood(); }
let awake = 0; const isLoading = () => want.length || inflight || patchBusy || patchAt?.n !== PN; // a paused picture is drawn again only while something about it may be changing
function frame(now) {
  requestAnimationFrame(frame); const raw = (now - last) / 1000; last = now; if (document.hidden || !moodNow) return; if (paused) { if (isLoading() || due.size) awake = max(awake, now + 1500); if (now > awake) return; }
  tick(min(.1, max(.001, raw))); draw(); meter(raw);
  if (playing && raw < .5) { frames++; slow += raw; if (frames === 90) { const f = slow / 90; frames = 0; slow = 0; if (f > .027 && Q.auto) climbDown(Q.rung + 1); } }
}
const skins = []; // every piece of the climber
/** Draws one of everything, out of sight, before anyone can walk: the first time a material is drawn its shader must be compiled, and that takes far longer than a frame. So they are all compiled first, where the browser can do that off this thread. */
async function rehearse(ready) {
  const g = new THREE.Group(), box = new THREE.BoxGeometry(.01, .01, .01), n = box.attributes.position.count, add = (m, s = box) => { const o = m.isMaterial ? new THREE.Mesh(s, m) : m; o.frustumCulled = false; o.castShadow = o.receiveShadow = true; g.add(o); return o; };
  box.setAttribute('color3', new THREE.BufferAttribute(new Float32Array(n * 3), 3)); box.setAttribute('glow', new THREE.BufferAttribute(new Float32Array(n), 1)); box.setAttribute('aC', new THREE.BufferAttribute(new Float32Array(n * 4), 4)); box.setAttribute('aD', new THREE.BufferAttribute(new Float32Array(n * 3), 3));
  [M.thing, M.wall, waterMat, beamStuff, beamMat(0, 0), new THREE.MeshBasicMaterial({ transparent: true, side: 2 })].forEach(m => add(m)); add(new THREE.InstancedMesh(box, M.bird, 1)); add(new THREE.InstancedMesh(box, M.hide, 1)); add(new THREE.InstancedMesh(box, M.leaf, 1)).customDepthMaterial = M.leafShadow; add(plume(1, .01, 0)).tick(.01, 0, .02);
  if (hasCompany) { const { active, material } = body.figure.climbers; for (const { geometry } of active.meshes) { geometry.userData.shared = true; add(material, geometry); } } // others' heads: one's own is never drawn
  if (wood) { add(new THREE.InstancedMesh(box, M.growth, 1)); box.setAttribute('skinIndex', new THREE.BufferAttribute(new Uint16Array(n * 4), 4)); box.setAttribute('skinWeight', new THREE.BufferAttribute(new Float32Array(n * 4).fill(.25), 4)); add(incarnate({ geo: box, bones: [{ p: -1, at: [0, 0, 0] }] })); }
  add(blockMesh({ a: new Float32Array(12), lo: [0, 0, 0], hi: [0, 0, 0], all: 1 }).mesh); for (const m of [M.leafShadow, M.rockShadow, M.blockShadow, M.farShadow]) if (m) add(new THREE.InstancedMesh(box, m, 1)).castShadow = false; g.position.copy(cam.position); g.position.y -= 2; scene.add(g);
  const shown = [body.body, ...skins, ...gripMarks].map(o => [o, o.visible, o.layers.mask]); shown.forEach(([o]) => { o.visible = true; o.layers.mask |= SEEN; }); lamps.forEach(l => { l.shadow.needsUpdate = true; }); Air.o.children.forEach(o => { o.visible = true; }); if (R.getContext().getExtension('KHR_parallel_shader_compile')) await Promise.race([Promise.all([R.compileAsync(scene, cam), Film.compile(R)]), wait(10000)]); await ready; lamps.forEach(l => { l.shadow.needsUpdate = true; }); draw(true);
  shown.forEach(([o, v, m]) => { o.visible = v; o.layers.mask = m; }); drop(g);
}
function draw(all) { adapt(); R.info.reset(); Film.draw(R, scene, cam, all); }

/** Close-up materials are computed by the generator once, and kept for the next visit. */
async function darkroom() {
  const N = 512, L = SHARED.LAYERS, tag = Larder.tagOf(GENERATOR_WASM), kept = await Larder.take('textures', tag), a = kept ?? new Uint8Array(N * N * 4 * L); let n = 0; if (!kept) await Promise.all(Array.from({ length: L }, (_, i) => Gen.ask('texture', i).then(r => { a.set(r.px, i * N * N * 4); $('go').textContent = `Loading ${round(++n / L * 100)}%`; }))).then(() => { Larder.keep('textures', tag, a); });
  const t = new THREE.DataArrayTexture(a, N, N, L); t.format = THREE.RGBAFormat; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.generateMipmaps = true; t.anisotropy = min(8, R.capabilities.getMaxAnisotropy()); t.needsUpdate = true; t.onUpdate = () => { t.image.data = null; }; U.uTex.value = t; sheets.open();
}

/** For the tests, and for looking about from the console. */
window.walk = { friends, works, laid, opened, joinOthers, tell, get live() { return live; }, get myId() { return myId; }, me, sites, tick, draw, travel, place, rehearse, frame, Q, KNOBS, choosePreset, bag, body, limb, ground, settle, press, act, take, rest, shadeTip, U, W, R, scene, cam, lamps, nodes, beasts, herds, boulders, fires, flocks: () => flocks, roost, dead, lightning, fire, doing, solve, get time() { return time; }, get paused() { return paused; }, get playing() { return playing; }, get day() { return day; }, set day(v) { day = v; }, get hot() { return hot; }, get job() { return job; }, get person() { return person; }, get wood() { return wood; }, fiends, spawn, darkAt, gloomAt, rotAt, woodIn, nightAt, reachOf, lampAt, growths, stream: now => { stream(now); Rocks.stream(now); }, rocks: Rocks, want: () => want.length + Rocks.left(), away: () => travelling || !!dying };
