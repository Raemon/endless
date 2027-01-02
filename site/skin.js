// What keeps a head out of what is drawn, and what that hides. Stones stand out of the boxes that stop a body by as much as a hand's breadth, and may be seen before those have come; and bodies pass through the lesser parts of what people build.
const Skin = (() => {
  const LASTS = .5; // how long what was looked up is good for, in seconds: stones may still be coming
  const SPARE = .6; // how much further about is looked than is asked for, in metres
  const ARMS = 2; // whoever looks along one line looks along others, to all that is in reach
  const NEAR = .4; // what is looked up about a head: as far as it is ever moved
  const ROUNDS = 6; // how often a ball is moved, at most
  const LEFT = .02; // a ball this far in yet after the last of them has no room
  const DEEP = .1; // how far in a ball may have got: a back seen from further off belongs to a stone that others hide
  const EVEN = 1e-4; // what is nearer by less is as near
  const SIZE = 12; // numbers to a triangle
  /** Looks up what is drawn about spots, and remembers it for the last two: a head, say, and the camera behind it. */
  function remembering(spare = SPARE) {
    let kept = []; const isGood = (k, { x, y, z }, r) => time - k.at < LASTS && hypot(x - k.x, y - k.y, z - k.z) + r <= k.r;
    return {
      about({ x, y, z }, r) {
        const known = kept.find(k => isGood(k, { x, y, z }, r)); if (known) return known;
        const made = { x, y, z, r: r + spare, at: time, found: Rocks.about(x, y, z, r + spare), blocks: Masonry.blocks(x, y, z, r + spare), parts: Masonry.parts(x, y, z, r + spare) }; kept = [made, ...kept.slice(0, 1)]; return made;
      },
      forget() { kept = []; },
    };
  }
  const touched = remembering(), seen = remembering(), behind = remembering(), held = remembering(.1); // what a head is felt for among, what hands reach, and what is between the head and a camera behind it, and what is about a hold: apart, for the first is far the fewest and the oftenest asked
  const tri = new THREE.Triangle(), ball = new Vector3(), nearest = new Vector3(), out = new Vector3();
  /** The triangles found, each as its corners and which way it faces, from the spot they were looked up about. */
  function facing({ x, y, z }, found) {
    const faces = new Float32Array(found.reduce((n, { I }) => n + I.length / 3, 0) * SIZE), { a, b, c } = tri, n = new Vector3(), from = new Vector3(); let at = 0;
    for (const { p, s, t, I } of found) {
      from.set(x - t.x * s, y, z - t.z * s); // heights are not counted from the tile
      for (let i = 0; i < I.length; i += 3) { [a, b, c].forEach((v, k) => v.fromArray(p, I[i + k]).sub(from).toArray(faces, at + k * 3)); tri.getNormal(n).toArray(faces, at + 9); if (n.lengthSq()) at += SIZE; }
    }
    return faces.subarray(0, at);
  }
  /** Which way out of what is nearest to the ball within `r`, into `out`, and how far; nothing if nothing is. */
  function wayOut(f, r) {
    let best = r, isBehind = false;
    for (let at = 0; at < f.length; at += SIZE) {
      const off = (ball.x - f[at]) * f[at + 9] + (ball.y - f[at + 1]) * f[at + 10] + (ball.z - f[at + 2]) * f[at + 11], behind = off < 0; if (abs(off) > best || off < -DEEP) continue;
      tri.a.fromArray(f, at); tri.b.fromArray(f, at + 3); tri.c.fromArray(f, at + 6); const d = tri.closestPointToPoint(ball, nearest).distanceTo(ball); if (behind && d > DEEP) continue;
      const winsTies = isBehind && !behind; if (d > best + (winsTies ? EVEN : -EVEN)) continue; // over an edge that two share, the one seen from the front says where the rock is
      best = d; isBehind = behind; if (behind || d < EVEN) out.fromArray(f, at + 9); else out.subVectors(ball, nearest).divideScalar(d);
    }
    return best < r ? isBehind ? r + best : r - best : 0;
  }
  /** How far the ball is from a block, and which way off it, into `off`; inside one, less than nothing, and the shortest way out. */
  const off = new Vector3(); function offBlock({ p, h, ways }) {
    const a = ball.x - p[0], b = ball.y - p[1], c = ball.z - p[2]; let out2 = 0, in_ = -Infinity, side = 0, sign = 1; off.set(0, 0, 0);
    for (let k = 0; k < 3; k++) { const w = ways[k], at = w[0] * a + w[1] * b + w[2] * c, by = abs(at) - h[k], s = at < 0 ? -1 : 1; if (by > in_) { in_ = by; side = k; sign = s; } if (by > 0) { out2 += by * by; off.x += w[0] * by * s; off.y += w[1] * by * s; off.z += w[2] * by * s; } }
    if (!out2) { off.fromArray(ways[side]).multiplyScalar(sign); return in_; } const far = sqrt(out2); off.divideScalar(far); return far;
  }
  /** As `wayOut`, for what people built: off the nearest block, or off the other parts if there is none. */
  function wayOffBuilt(about, r) { let best = r; for (const b of about.blocks) { const d = offBlock(b); if (d < best) { best = d; out.copy(off); } } return r - best || (about.parts.length ? wayOut(about.walls ??= facing(about, about.parts), r) : 0); }
  const openIn = (about, x, y, z, dx, dy, dz, onlyWhatStops) => {
    let open = Rocks.along({ x, y, z, dx, dy, dz, t: 1 }, about.found); if (about.parts.length) open = Rocks.along({ x, y, z, dx, dy, dz, t: open }, about.parts);
    for (const b of about.blocks) { if (onlyWhatStops && !b.stops) continue; const at = entry(b, x - about.x, y - about.y, z - about.z, dx, dy, dz, open); if (at > 0) open = at; } return open;
  };
  return {
    /** Moves a spot until no rock is within `r` of it, nor anything built within `built`, or for so many rounds. Gives whether it came clear. */
    clear(spot, r, built) {
      const about = touched.about(spot, NEAR), rock = about.rock ??= facing(about, about.found); ball.subVectors(spot, about); let far = 0;
      for (let i = 0; i < ROUNDS; i++) { far = wayOut(rock, r); if (far) ball.addScaledVector(out, far); const more = built > 0 ? wayOffBuilt(about, built) : 0; if (more) ball.addScaledVector(out, more); far = max(far, more); if (!far) break; }
      Object.assign(spot, { x: ball.x + about.x, y: ball.y + about.y, z: ball.z + about.z }); return far < LEFT;
    },
    /** How much of a way is open, as far as what is drawn goes; or, of what people built, only what stops a body. */
    along(x, y, z, dx, dy, dz, onlyWhatStops) {
      const far = hypot(dx, dy, dz), about = far > ARMS ? behind.about({ x: x + dx / 2, y: y + dy / 2, z: z + dz / 2 }, far / 2) : seen.about({ x, y, z }, ARMS);
      return openIn(about, x, y, z, dx, dy, dz, onlyWhatStops);
    },
    /** The same for many short ways, all within `r` of a spot. */
    near(spot, r) { const about = held.about(spot, r); return (...way) => openIn(about, ...way); },
    forget() { held.forget(); touched.forget(); seen.forget(); behind.forget(); },
  };
})();
onLeaving(Skin.forget);
