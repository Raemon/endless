// Looking for what can be used, and using it. Whatever the generator, or something left lying, offers a hand is a `hot`; ACT says what each kind of them does.

/** For each: what E would do to it now, in a word, or nothing; what it is called, when there is something to be done with it; and the doing. What the generator offers that is not here is passed over. */
const ACT = {
  take: { verb: h => has(h.d) ? '' : full() ? bag.items.length ? 'swap' : 'full' : 'take', name: h => [TOOLS[h.d]], do: take },
  wear: { verb: h => gain(h.d) > 0 ? 'wear' : '', name: h => [WEAR[h.d][0]], do: wear },
  rest: { verb: () => 'rest', name: () => ['seat'], do() { restAt(me.x, me.z); me.sit = .01; Snd.puff(300, .1, .8, 1); Snd.note(0, .1, 0, 2); } },
  work: { verb: h => verbWork(h.site.secrets[h.s], h.d), name: h => PART[WORK[h.site.secrets[h.s].how].part], do: h => workOn(h.site, h.s, h.d) },
  hear: { verb: () => 'touch', name: () => PART.sign, do: h => hear(h.site.secrets[h.s]) },
  view: { verb: h => h.site.sight ? 'look' : '', name: () => ['metal', 'glass'], do: h => lookOut(h.site) },
  push: { verb: () => 'push', name: () => ['stone', 'boulder'], do: h => shove(h.b) },
  errand: { verb: h => !errandOf(h) || h.site?.sent ? '' : job ? 'swap' : full() ? 'full' : 'take', name: h => wrapOf(parcelOf(h)), do: accept },
  deliver: { verb: h => job === h.job ? 'give' : '', name: () => ['person', 'waiting'], do: deliver },
};
/** What using a thing would do now, or nothing: whoever got in some other way has got in. */
const verbOf = h => h.by && !h.by.some(k => h.site.secrets[k].done) && !inSight(h, .1) ? '' : ACT[h.act].verb(h);
function act() { if (bird) { bird.t = 99; return; } const h = hot; if (h && verbOf(h)) ACT[h.act].do(h); }

let hot = null, best = null, nearest = 0; const dir = new Vector3();
const weigh = h => { if (!h || h.off) return; const dx = h.x - me.x, dy = h.y - me.y - me.eye * me.size, dz = h.z - me.z, d = hypot(dx, dy, dz); if (d > h.r * max(1, me.size * .6) + .4) return; const off = Math.acos(clamp((dx * dir.x + dy * dir.y + dz * dir.z) / d, -1, 1)) - min(.5, .55 / d); if (off < nearest) { nearest = off; best = h; } };
/** Whether nothing solid stands between the eye and a thing, but for the last bit, `but` metres of it, which may be the thing itself. */
const inSight = (h, but = .8) => { const x = me.x, y = me.y + me.eye * me.size, z = me.z, dx = h.x - x, dy = h.y - y, dz = h.z - z, l = hypot(dx, dy, dz); if (l < but + .1) return true; const k = 1 - but / l; return ground.raycast(x, y, z, dx * k, dy * k, dz * k) >= 1; };
function look() {
  best = null; nearest = .2; for (const s of sites.values()) if (s.hots && hypot(s.x - me.x, s.z - me.z) < 110) s.hots.forEach(weigh); for (const t of temp) weigh(t.hot); for (const b of boulders) weigh(b.hot); if (best?.site && !inSight(best)) best = null;
  if (best !== hot) { hot = best; labelling.now(); if (hot && playing) Snd.puff(1500, .012, .05, 4); } label();
}

/** The glass has been left pointing at something: the eye follows, and a light stands there for a while. */
function lookOut(s) { const [x, y, z] = s.sight, from = me.yaw, p0 = me.pitch, turn = angTo(from, atan2(me.x - x, me.z - z)), up = atan2(y + 12 - me.y - 1.6, hypot(x - me.x, z - me.z)) - p0, t0 = time; Snd.note(7, .1, 0, 2); pillar(x, z, 16); const swing = () => { const k = smooth(0, 1.1, time - t0); me.yaw = from + turn * k; me.pitch = p0 + up * k; if (k < 1) later(.001, swing); }; swing(); }
