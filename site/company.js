// What a world's walkers have in common: what is open, what lies about, the time and the weather. What lives is in minding.js.
let myId = 0, myTurn = 0, wasRoomAlive = false;

/** What the server said it knows, while meeting. */
const known = new Set();

/* ---- Things opened and taken ---- */

const secretOf = key => { const s = sites.get(key.split('#')[0]); return s?.grp && s.secrets.find(q => q.key === key); };
const isInEarshot = q => hypot(q.s.x + q.p[0] - me.x, q.s.z + q.p[2] - me.z) < 90;

function openForAll(key) {
  if (opened.has(key)) return;
  opened.add(key);
  works.delete(key);
  tell('opened', [key]);
}

function showOpened(key) {
  const q = secretOf(key), s = key.endsWith('sent') && sites.get(key.slice(0, -4));
  if (q) solve(q, !isInEarshot(q));
  if (s?.grp) sentOff(s);
}

onWord('opened', (from, keys) => {
  if (!from) keys.forEach(key => known.add(key));
  const fresh = keys.filter(key => !opened.has(key));

  for (const key of fresh) { opened.add(key); works.delete(key); }
  fresh.forEach(showOpened);
  for (const s of sites.values()) s.tidied = false; // so that `places` puts away what has been taken
});

/* ---- How far workings are turned that are not open yet ---- */

const works = new Map(), untold = new Set(), pending = new Map();

function worked(key, state) {
  if (!hasCompany) return;
  works.set(key, state);
  if (!live) { untold.add(key); return; }
  pending.set(key, (pending.get(key) ?? 0) + 1);
  tell('works', [[key, state]]);
}

/** While a turn of one's own is on its way it will come after whatever is heard, so that need not be shown. */
function isOvertaken(from, key) {
  const left = pending.get(key) ?? 0;
  if (from === myId && left) pending.set(key, left - 1);
  return left > 0 || (!from && untold.has(key));
}

function hearWork(from, key, state) {
  if (!from) known.add(key);
  if (isOvertaken(from, key) || opened.has(key)) return;
  works.set(key, state);
  const q = secretOf(key);
  if (q && (from || !WORK[q.how].always)) follow(q, state);
}

onWord('works', (from, some) => {
  for (const [key, state] of some) hearWork(from, key, state);
  labelling.now();
});

/* ---- Tools that lie about ---- */

const laid = new Map(), MOST_LAID = 200;
const lyingAs = tag => temp.find(t => t.hot?.tag === tag);
const isThing = thing => { const [id, x, y, z, look] = thing; return isIndex(id, TOOLS) && areNumbers(x, y, z) && isLook(look); };

function layForAll(tag, thing) {
  if (!hasCompany) return;
  laid.set(tag, { thing, until: time + 900, isTold: live });
  tell('lay', tag, thing);
}

function takeForAll(tag) {
  laid.delete(tag);
  tell('take', tag);
}

function removeLaid(tag) {
  laid.delete(tag);
  const t = lyingAs(tag);
  if (t) tempKill(t);
}

/** Going somewhere else clears the stage, but what lies about lies there still. */
function layAgain() {
  for (const [tag, { thing, until }] of laid) {
    if (until < time) laid.delete(tag);
    else if (!lyingAs(tag)) lie(tag, ...thing);
  }
}

onWord('lay', (from, tag, thing) => {
  if (!from) known.add(tag);
  if (laid.has(tag) || laid.size >= MOST_LAID || !isThing(thing)) return;
  laid.set(tag, { thing, until: time + 900, isTold: true });
  if (moodNow && !travelling) lie(tag, ...thing);
});

onWord('take', (_, tag) => removeLaid(tag));

/* ---- Time: the server's, while there is one ---- */

const clock = { day: 0, at: 0, pace: 0, asked: -1 };

const clockDay = () => clock.day + (performance.now() - clock.at) / 1000 * clock.pace;

function passDay(rate) {
  if (!live) return day + dt * rate;
  if (abs(rate - clock.asked) > 1e-4) { clock.asked = rate; tell('pace', rate); }
  return clockDay();
}

function setClock(now, pace) {
  if (now !== null) Object.assign(clock, { day: now, pace, at: performance.now() });
}

onWord('day', setClock);

/* ---- Weather: whoever has been awake longest has the wind, and the others' drifts to where it is ---- */

const blowing = every(3), gale = { dx: 0, dz: 0 };

const isEldest = (among = () => true) => ![...friends.values()].some(f => !f.away && f.turn < myTurn && among(f));

function blowTogether() {
  if (!live || !friends.size) return;
  if (!isEldest()) driftToGale();
  else if (blowing()) tell('say', 'wind', W.a, W.dx, W.dz);
}

function driftToGale() {
  const k = 1 - exp(-dt * .4), x = gale.dx * k, z = gale.dz * k;
  W.dx += x;
  W.dz += z;
  gale.dx -= x;
  gale.dz -= z;
}

onWord('wind', (_, a, dx, dz) => {
  if (!areNumbers(a, dx, dz)) return;
  W.a = a;
  if (hypot(dx - W.dx, dz - W.dz) > 3000) Object.assign(W, { dx, dz });
  Object.assign(gale, { dx: dx - W.dx, dz: dz - W.dz });
});

onWord('strike', (_, spot) => {
  const { x, y, z, t } = spot;
  if (playing && areNumbers(x, y, z, t) && isNear(me, spot, 1500)) boltAt(spot);
});

onWord('vine', (_, x, y, z) => { if (areNumbers(x, y, z) && isNear(me, { x, z }, 800)) sprout(x, y, z); });

/* ---- Meeting ---- */

onWord('world', (id, now, pace, others) => {
  myId = id;
  myTurn = 0;
  wasRoomAlive = now !== null;
  known.clear();
  setClock(now ?? day, pace);
  for (const other of others) befriend(...other);
});

onWord('ready', () => {
  clock.asked = -1;
  gearTold = '';
  tell('day', day);
  tellWhatIsNew();
  tell('awake', playing);
  showLine();
});

/** What the server did not say it knew: it may have forgotten, or this was done while the line was down. */
function tellWhatIsNew() {
  tellInParts('opened', [...opened].filter(key => !known.has(key)), 1000);
  tellInParts('works', [...works].filter(([key]) => untold.has(key) || !known.has(key)), 200);
  untold.clear();
  for (const [tag, one] of laid) if (!known.has(tag)) tellLaid(tag, one);
}

function tellInParts(kind, all, size) {
  for (let i = 0; i < all.length; i += size) tell(kind, all.slice(i, i + size));
}

/** One that was told, to a server that has forgotten nothing else, has been taken meanwhile. */
function tellLaid(tag, one) {
  if (wasRoomAlive && one.isTold) { removeLaid(tag); return; }
  one.isTold = true;
  tell('lay', tag, one.thing);
}

onWord('alone', () => {
  pending.clear();
  [...friends.values()].forEach(part);
  showLine();
});

onWord('came', id => befriend(id));
onWord('went', id => { const f = friends.get(id); if (f) part(f); });
onWord('gear', (id, gear) => { const f = friends.get(id); if (f) { f.gear = gear; equip(f); } });

onWord('turn', (id, turn) => {
  if (id === myId) myTurn = turn;
  const f = friends.get(id);
  if (f) f.turn = turn;
});

/** Whenever the walk begins or is left off. */
function comeOrGo() {
  if (playing) doubtMinding(); else if (body && moodNow) showLastPosture();
  tell('awake', playing);
  offerJoin();
  if (isOutdated && !playing) location.reload();
}

/* ---- The title page ---- */

const showLine = () => { $('cut').toggleAttribute('hidden', !hasCompany || live); };
const isHere = () => !$('go').disabled && toHash(draft) === toHash(world);
const offerJoin = () => { $('join').hidden = !nearestFriend() || !isHere(); };

async function joinOthers() {
  const f = nearestFriend();
  if (!f || travelling) return;
  setOut();
  fadeToSky();
  const { x, z } = ascent ? footNear(f) : { x: f.x + 1.5, z: f.z + 1.5 };
  await travel(x, z, true);
  if (!ascent) restAt(me.x, me.z);
}

async function invite(button) {
  const url = location.origin + location.pathname + '#' + toHash(world), says = button.textContent;
  if (touch && navigator.share) { navigator.share({ url }).catch(() => {}); return; }
  await navigator.clipboard.writeText(url);
  button.textContent = 'Copied';
  await wait(1500);
  button.textContent = says;
}

$('join').onclick = joinOthers;
for (const button of document.querySelectorAll('.invite')) {
  button.hidden = !hasCompany;
  button.onclick = () => invite(button);
}
