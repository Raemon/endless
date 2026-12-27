// The line to the others. Whoever opens the same address walks in the same world, if the page came from a server that can join them (server/);
// anywhere else nobody is there, `live` stays false, and everything below does nothing. What is said goes as [kind, ...]; `onWord` says what is made of it.
const words = new Map(), onWord = (kind, f) => { words.set(kind, f); }, hasCompany = !!document.querySelector('meta[name=company]');
let line = null, live = false, myId = 0, tries = 0;
/** Everybody else in this world by number, friends.js has what they look like. */
const friends = new Map();
const tell = (...word) => { if (live) line.send(JSON.stringify(word)); };
/** Calls the server, and again whenever the line breaks, but not while nobody is playing: a page left open need not keep a server up. Comes back once this world is as the others have it. */
const meetUp = address => new Promise(ok => {
  if (!hasCompany) { ok(); return; }
  const call = () => {
    const l = line = new WebSocket(`${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/walk?w=${address}`); l.binaryType = 'arraybuffer';
    l.onmessage = ({ data }) => { try { if (typeof data === 'string') { const [kind, ...said] = JSON.parse(data); if (kind === 'ready') { live = true; tries = 0; words.get('ready')(); ok(); } else words.get(kind)?.(...said); } else stoodSo(data); } catch (e) { console.warn('Not understood', e); } };
    l.onclose = () => { if (live) { live = false; words.get('alone')(); } ok(); again(); };
  };
  const again = () => { setTimeout(() => { if (playing) call(); else again(); }, min(30, 2 ** tries++) * 1000 * (.75 + random() * .5)); };
  call();
});
