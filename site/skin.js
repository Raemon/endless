// What keeps a head out of the stones as they are drawn: they stand out of the boxes that stop a body by as much as a hand's breadth, and may be seen before those have come.
const Skin = (() => {
  const AROUND = .8, LASTS = .25, ROUNDS = 6, SIZE = 12, EVEN = 1e-4, DEEP = .1; // how much further about is looked at once, and how long that is good for; then how often a ball is moved, at most; numbers to a triangle; how much nearer is nearer; and how far in a ball may have got: a back seen from further off belongs to a stone that others hide
  const PLACES = 3, LONG = 8; let kept = []; // the head, the camera behind it and the way between them, each looked about once; and a ray this long is not worth it
  /** What is drawn about a spot, as far as `r`. */
  function about({ x, y, z }, r) {
    kept = kept.filter(k => time - k.at < LASTS); let k = kept.find(k => hypot(x - k.x, y - k.y, z - k.z) + r <= k.r);
    if (!k) { k = { x, y, z, r: r + AROUND, at: time, found: Rocks.about(x, y, z, r + AROUND) }; kept.unshift(k); kept.length = min(kept.length, PLACES); } return k;
  }
  /** Those triangles, each as its corners and which way it faces. */
  function facing(found, x, y, z) {
    const faces = new Float32Array(found.reduce((n, { I }) => n + I.length / 3, 0) * SIZE), a = new Vector3(), b = new Vector3(), c = new Vector3(), n = new Vector3(), from = new Vector3(); let at = 0;
    for (const { p, s, t, I } of found) { from.set(x - t.x * s, y - t.y * s, z - t.z * s);
      for (let i = 0; i < I.length; i += 3) { [a, b, c].forEach((v, k) => v.fromArray(p, I[i + k]).sub(from).toArray(faces, at + k * 3)); n.crossVectors(b.sub(a), c.sub(a)).normalize().toArray(faces, at + 9); if (n.lengthSq()) at += SIZE; } }
    return faces.subarray(0, at);
  }
  const spot = new Vector3(), edge = new Vector3();
  /** The nearest to `p` on one side of a triangle, into `spot` if it is nearer than that already is. */
  function besideEdge(f, i, j, p) {
    const ex = f[j] - f[i], ey = f[j + 1] - f[i + 1], ez = f[j + 2] - f[i + 2], k = clamp(((p.x - f[i]) * ex + (p.y - f[i + 1]) * ey + (p.z - f[i + 2]) * ez) / (ex * ex + ey * ey + ez * ez || 1), 0, 1);
    edge.set(f[i] + ex * k, f[i + 1] + ey * k, f[i + 2] + ez * k); if (edge.distanceToSquared(p) < spot.distanceToSquared(p)) spot.copy(edge);
  }
  /** Whether a spot in the plane of a triangle is on the inner side of one of its sides. */
  const isWithin = (f, at, i, j, q) => { const ex = f[j] - f[i], ey = f[j + 1] - f[i + 1], ez = f[j + 2] - f[i + 2], x = q.x - f[i], y = q.y - f[i + 1], z = q.z - f[i + 2]; return (ey * z - ez * y) * f[at + 9] + (ez * x - ex * z) * f[at + 10] + (ex * y - ey * x) * f[at + 11] >= 0; };
  function nearestOn(f, at, p, off) {
    const [a, b, c] = [at, at + 3, at + 6]; spot.set(p.x - f[at + 9] * off, p.y - f[at + 10] * off, p.z - f[at + 11] * off);
    if (isWithin(f, at, a, b, spot) && isWithin(f, at, b, c, spot) && isWithin(f, at, c, a, spot)) return; spot.set(f[a], f[a + 1], f[a + 2]); besideEdge(f, a, b, p); besideEdge(f, b, c, p); besideEdge(f, c, a, p);
  }
  const p = new Vector3(), out = new Vector3();
  /** Which way out of what is nearest within `r`, and how far; nothing if nothing is. */
  function wayOut(f, r) {
    let best = r, isBehind = false;
    for (let at = 0; at < f.length; at += SIZE) {
      const off = (p.x - f[at]) * f[at + 9] + (p.y - f[at + 1]) * f[at + 10] + (p.z - f[at + 2]) * f[at + 11]; if (abs(off) > best) continue;
      const behind = off < 0; if (off < -DEEP) continue; nearestOn(f, at, p, off); const d = spot.distanceTo(p); if (behind && d > DEEP || d > best + (isBehind && !behind ? EVEN : -EVEN)) continue; // over an edge that two share, the one that is seen from the front says where the rock is
      best = d; isBehind = behind; if (behind || d < EVEN) out.fromArray(f, at + 9); else out.subVectors(p, spot).divideScalar(d);
    }
    return best < r ? isBehind ? r + best : r - best : 0;
  }
  return {
    /** Moves a spot until nothing drawn is within `r` of it, if there is such a place close by. */
    clear(spot, r) {
      const k = about(spot, r * 2), faces = k.faces ??= facing(k.found, k.x, k.y, k.z); p.set(spot.x - k.x, spot.y - k.y, spot.z - k.z);
      for (let i = 0; i < ROUNDS; i++) { const far = wayOut(faces, r); if (!far) break; p.addScaledVector(out, far); } spot.x = p.x + k.x; spot.y = p.y + k.y; spot.z = p.z + k.z;
    },
    /** How much of a way is open, as far as stones are drawn. */
    along(x, y, z, dx, dy, dz) {
      const long = hypot(dx, dy, dz), among = long < LONG ? about({ x: x + dx / 2, y: y + dy / 2, z: z + dz / 2 }, long / 2).found : undefined; return Rocks.along({ x, y, z, dx, dy, dz, t: 1 }, among);
    },
    forget() { kept = []; },
  };
})();
onLeaving(Skin.forget);
