// The line to the others. Without a server that can join them (server/), `live` stays false and `tell` does nothing.
const BUILD = document.querySelector('meta[name=company]')?.content, hasCompany = !!BUILD;
const OLD_BUILD = 4001, LONGEST_SILENCE = 40_000;

let line = null, live = false, isOutdated = false, tries = 0, heardAt = 0;

const words = new Map(), onWord = (kind, f) => { words.set(kind, f); };
const tell = (...word) => { if (live) line.send(JSON.stringify(word)); };

const areNumbers = (...v) => v.every(Number.isFinite);
const isIndex = (v, list) => Number.isInteger(v) && v >= 0 && v < list.length;

const lineTo = address => `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/walk?w=${address}&build=${BUILD}`;

/** Resolves once in step with the others, or once it is clear that nobody answers. */
const meetUp = address => new Promise(done => {
  if (!hasCompany) return done();

  const call = () => {
    tries++;
    line = new WebSocket(lineTo(address));
    line.binaryType = 'arraybuffer';
    line.onmessage = ({ data }) => { heardAt = performance.now(); hearWord(data, done); };
    line.onclose = ({ code }) => { isOutdated ||= code === OLD_BUILD; lineBroke(); done(); callWhilePlaying(); };
  };

  const callWhilePlaying = () => {
    if (isOutdated) return;
    const pause_ = playing ? min(30, 2 ** tries) * 1000 * (.75 + random() * .5) : 1000;
    setTimeout(() => playing ? call() : callWhilePlaying(), pause_);
  };

  call();
});

function hearWord(data, done) {
  try {
    if (typeof data !== 'string') return stoodSo(data);
    const [kind, ...said] = JSON.parse(data);
    if (kind === 'ready') { live = true; tries = 0; done(); }
    words.get(kind)?.(...said);
  } catch (e) { console.warn('Not understood', e); }
}

function lineBroke() {
  live = false;
  words.get('alone')();
}

/** A line can die without a word. The server says the time every fifteen seconds, so a long silence is the end of it. */
function mindTheLine() {
  if (!live || performance.now() - heardAt < LONGEST_SILENCE) return;
  const { onclose } = line;
  line.onclose = line.onmessage = null;
  line.close();
  onclose({ code: 0 });
}
