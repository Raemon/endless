// Things that take long to make and always come out the same are kept in the browser between visits. Each has a `tag` for what it was made by: under another tag there is nothing.
// Everything here may fail, in a private window for one, and then things are made again. It runs in workers too, which are handed its source, so nothing in here can see the page.
const larder = () => {
  const SHELF = 'things', LONGEST = 1500;
  let opened;
  const open = () => opened ??= new Promise((ok, no) => {
    const ask = indexedDB.open('endless-made', 1);
    ask.onupgradeneeded = () => ask.result.createObjectStore(SHELF);
    ask.onsuccess = () => ok(ask.result);
    ask.onerror = ask.onblocked = no;
  });
  const done = ask => new Promise((ok, no) => { ask.onsuccess = () => ok(ask.result); ask.onerror = no; });
  const shelf = async mode => (await open()).transaction(SHELF, mode).objectStore(SHELF);
  const tooLong = () => new Promise(ok => setTimeout(ok, LONGEST));
  return {
    /** What is kept under a name, or undefined. */
    async take(name, tag) {
      try { const found = await Promise.race([shelf('readonly').then(s => done(s.get(name))), tooLong()]); return found?.tag === tag ? found.thing : undefined; } catch { return undefined; }
    },
    async keep(name, tag, thing) {
      try { await done((await shelf('readwrite')).put({ tag, thing }, name)); } catch { /* it will be made again */ }
    },
    /** A tag for a long text: what it was made by. */
    tagOf(text) { let h = 0x811C9DC5; for (let i = 0; i < text.length; i += 7) h = Math.imul(h ^ text.charCodeAt(i), 0x01000193); return text.length + ':' + (h >>> 0); },
  };
};
const Larder = larder();
