// The climber's clothes, hair and head. Sculpting them takes seconds, so a worker does it, while the world is made, and sends the shapes.
const Tailor = (() => {
  /** Shapes as plain arrays, which can be sent, and as shapes again. Runs in the worker too, so it sees nothing outside itself. */
  const unpick = g => {
    const plain = a => ({ array: a.array, size: a.itemSize, normalized: a.normalized });
    return { attributes: Object.entries(g.attributes).map(([k, a]) => [k, plain(a)]), morphs: Object.entries(g.morphAttributes).map(([k, all]) => [k, all.map(plain)]), index: g.index.array, isRelative: g.morphTargetsRelative };
  };
  const sew = q => {
    const g = new THREE.BufferGeometry(), had = new Map(), made = a => { if (!had.has(a.array)) had.set(a.array, new THREE.BufferAttribute(a.array, a.size, a.normalized)); return had.get(a.array); }; // two names for one list stay one
    for (const [k, a] of q.attributes) g.setAttribute(k, made(a));
    for (const [k, all] of q.morphs) g.morphAttributes[k] = all.map(made);
    g.setIndex(new THREE.BufferAttribute(q.index, 1)); g.morphTargetsRelative = q.isRelative; return g;
  };

  const SCRIPTS = ['three.min.js', 'climber.js'].map(name => new URL(name, document.baseURI).href);
  const work = (look, scripts) => `self.window=self; importScripts(...${JSON.stringify(scripts)}); const unpick=${unpick}, figure=new Climb.Figure(); figure.wear('${look}'); postMessage([...figure.parts].map(([name,g])=>[name,unpick(g)]));`;

  const made = look => new Promise((ok, no) => {
    const url = URL.createObjectURL(new Blob([work(look, SCRIPTS)], { type: 'text/javascript' })), w = new Worker(url), done = f => v => { w.terminate(); URL.revokeObjectURL(url); f(v); };
    w.onmessage = done(({ data }) => ok(new Map(data.map(([name, q]) => [name, sew(q)]))));
    w.onerror = done(no);
  });

  const making = {};
  return {
    /** Has a look made, for when it is wanted. */
    start(look) { return making[look] ??= made(look).catch(() => undefined); },
    /** Dresses the climber. Where workers cannot start it is done here, and holds up the page. */
    async dress(look) { body.figure.wear(look, await this.start(look)); },
  };
})();
