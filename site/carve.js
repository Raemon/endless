// The climber's face is carved out of a formula, which takes most of a second: a worker does that, from the moment the page opens, and keeps it for the next visit.
// Gives what `Climb.takeFace` wants, or nothing where there can be no such worker, and then it is carved here when it is put on.
const carved = new Promise(done => {
  try {
    const [three, climber] = ['three.min.js', 'climber.js'].map(file => new URL(file, document.baseURI).href);
    const carve = async (three, climber, { take, keep, tagOf }) => {
      const tag = tagOf(await (await fetch(climber)).text()), kept = await take('face', tag);
      if (!kept) self.importScripts(three, climber);
      const face = kept ?? Climb.carveFace();
      postMessage(face);
      if (!kept) await keep('face', tag, face);
    };
    const body = `(${carve})(${JSON.stringify(three)}, ${JSON.stringify(climber)}, (${larder})()).catch(() => {}).then(() => postMessage(null));`;
    const url = URL.createObjectURL(new Blob([body], { type: 'text/javascript' })), worker = new Worker(url);
    worker.onmessage = e => { done(e.data); if (!e.data) worker.terminate(); }; // the last it says is nothing
    worker.onerror = e => { e.preventDefault(); done(null); };
    setTimeout(done, 8000, null);
  } catch { done(null); }
});
