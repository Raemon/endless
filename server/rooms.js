// What the walkers in one world share. It knows no rules of the game, so the game can change without it.

const MOST_WALKERS = 12, MOST_OPENED = 5_000, MOST_WORKS = 2_000, MOST_LAID = 200;
const MOST_ROOMS = 1_000, MOST_KEPT = 500_000;
const LAID_FOR = 900_000;
const BATCH = { opened: 1_000, works: 200 };

/** Days a second: twice the quickest tool's, in site/day.js. */
const FASTEST = 2 / 13;

const NEARBY = 420, GLIMPSE_AWAKE = 1_000, GLIMPSE_AWAY = 5_000;

/** The front of a posture, as site/postures.js writes it: x and z, then how much detail follows. */
const POSE = { x: 0, z: 16, detail: 29, head: 32, most: 1_000 };

/** What may be passed on unread. Nothing the server itself says may be here. */
const SAID = new Set(['herd', 'fiends', 'kill', 'alarm', 'vine', 'strike', 'wind']), LONGEST_SAID = 4_000;

/** A place; one of its secrets, its parcel, or something found in it. */
const KEY = /^-?\d{1,7},-?\d{1,7}(#\d{1,2}|sent|(take|wear)-?\d{1,4}\.\d(,-?\d{1,4}\.\d){2})?$/;
const TAG = /^[a-z0-9]{1,12}$/;
const ADDRESS = /^w\d{1,10}(\.[a-z]\d{1,3}){0,12}$/;

const isNumber = Number.isFinite;
const areNumbers = (n, v) => Array.isArray(v) && v.length === n && v.every(isNumber);
const isKey = k => typeof k === 'string' && KEY.test(k);
const isTag = k => typeof k === 'string' && TAG.test(k);
const isState = v => isNumber(v) || (Array.isArray(v) && v.length <= 64 && areNumbers(v.length, v));
const isThing = v => Array.isArray(v) && v.length === 5 && areNumbers(4, v.slice(0, 4)) && areNumbers(3, v[4]);
const isGear = v => Array.isArray(v) && v.length === 6 && JSON.stringify(v).length < 300;

const whereIs = pose => [pose.readDoubleBE(POSE.x), pose.readDoubleBE(POSE.z)];
const areNear = (a, b) => a && b && Math.hypot(a[0] - b[0], a[1] - b[1]) < NEARBY;

function onlyWhere(pose) {
  const glimpse = Buffer.from(pose.subarray(0, 4 + POSE.head));
  glimpse[4 + POSE.detail] = 0;
  return glimpse;
}

function* batches(all, size) {
  for (let i = 0; i < all.length; i += size) yield all.slice(i, i + size);
}

export class Room {
  walkers = new Map(); opened = new Set(); works = new Map(); laid = new Map();
  day = null; setAt = 0; pace = 0;
  nextId = 1; nextTurn = 1;

  constructor({ now = Date.now, hasSpace = () => true } = {}) { Object.assign(this, { now, hasSpace }); }

  get size() { return this.opened.size + this.works.size; }
  get isFull() { return this.walkers.size >= MOST_WALKERS; }

  /* ---- Coming and going ---- */

  join(send) {
    const walker = { id: this.nextId++, send, turn: 0, pace: 0, gear: null, pose: null, place: null, glimpsed: new Map() };

    this.greet(walker);
    this.walkers.set(walker.id, walker);
    this.toOthers(walker, ['came', walker.id]);
    return walker.id;
  }

  greet(walker) {
    const say = (...word) => walker.send(JSON.stringify(word));
    this.forgetOldThings();

    say('world', walker.id, this.today(), this.pace, [...this.walkers.values()].map(o => [o.id, o.gear, o.turn]));
    for (const keys of batches([...this.opened], BATCH.opened)) say('opened', 0, keys);
    for (const some of batches([...this.works], BATCH.works)) say('works', 0, some);
    for (const [tag, { thing }] of this.laid) say('lay', 0, tag, thing);
    this.showEverybody(walker);
    say('ready', 0);
  }

  showEverybody(walker) {
    for (const other of this.walkers.values()) if (other !== walker && other.pose) walker.send(other.pose, true);
  }

  leave(id) {
    if (!this.walkers.delete(id)) return;
    for (const other of this.walkers.values()) other.glimpsed.delete(id);
    this.toAll(['went', id]);
    this.setClock();
  }

  /* ---- Time ---- */

  today() { return this.day === null ? null : this.day + (this.now() - this.setAt) / 1000 * this.pace; }

  /** Time goes at the mean of what those awake ask for. */
  setClock() {
    const awake = [...this.walkers.values()].filter(w => w.turn);

    this.day = this.today();
    this.setAt = this.now();
    this.pace = awake.length ? awake.reduce((sum, w) => sum + w.pace, 0) / awake.length : 0;
    this.tellTime();
  }

  tellTime() { this.toAll(['day', this.today(), this.pace]); }

  /* ---- Passing on ---- */

  toAll(word) { this.toOthers(null, word); }

  toOthers(walker, word, isSpare = false) {
    const text = JSON.stringify(word);
    for (const other of this.walkers.values()) if (other !== walker && (!isSpare || other.turn)) other.send(text, isSpare);
  }

  passOnPose(id, bytes) {
    const walker = this.walkers.get(id);
    if (!walker || bytes.length < POSE.head || bytes.length > POSE.most) return;

    walker.pose = Buffer.concat([Buffer.alloc(4), bytes]);
    walker.pose.writeUInt32LE(id);
    walker.place = whereIs(bytes);
    for (const other of this.walkers.values()) if (other !== walker) this.showPose(walker, other);
  }

  /** Whole to those near by; to the rest, now and then, only where. */
  showPose(walker, other) {
    if (other.turn && areNear(walker.place, other.place)) { other.send(walker.pose, true); return; }

    const gap = other.turn ? GLIMPSE_AWAKE : GLIMPSE_AWAY;
    if (this.now() - (other.glimpsed.get(walker.id) ?? -Infinity) < gap) return;
    other.glimpsed.set(walker.id, this.now());
    other.send(onlyWhere(walker.pose), true);
  }

  /* ---- Listening. Whatever is not understood is passed over ---- */

  hear(id, word) {
    const walker = this.walkers.get(id);
    if (!walker || !Array.isArray(word) || !Object.hasOwn(HEARD, word[0])) return;
    HEARD[word[0]](this, walker, ...word.slice(1));
  }

  open(walker, keys) {
    if (!Array.isArray(keys)) return;
    const fresh = [...new Set(keys)].filter(k => isKey(k) && !this.opened.has(k));

    for (const key of fresh) this.rememberOpen(key);
    if (fresh.length) this.toOthers(walker, ['opened', walker.id, fresh]);
  }

  rememberOpen(key) {
    this.works.delete(key);
    if (this.opened.size < MOST_OPENED && this.hasSpace()) this.opened.add(key);
  }

  /** Told to everybody, whoever turned it too: all then see the last turn that came here. */
  work(walker, some) {
    if (!Array.isArray(some)) return;
    const good = some.filter(one => Array.isArray(one) && isKey(one[0]) && isState(one[1])).map(([key, state]) => [key, state]);

    for (const [key, state] of good) this.rememberWork(key, state);
    if (good.length) this.toAll(['works', walker.id, good]);
  }

  rememberWork(key, state) {
    if (this.opened.has(key)) return;
    if (this.works.has(key) || (this.works.size < MOST_WORKS && this.hasSpace())) this.works.set(key, state);
  }

  lay(walker, tag, thing) {
    if (!isTag(tag) || !isThing(thing) || this.laid.has(tag)) return;

    this.forgetOldThings();
    if (this.laid.size >= MOST_LAID) return;
    this.laid.set(tag, { thing, until: this.now() + LAID_FOR });
    this.toOthers(walker, ['lay', walker.id, tag, thing]);
  }

  forgetOldThings() {
    for (const [tag, { until }] of this.laid) if (until < this.now()) this.laid.delete(tag);
  }

  take(walker, tag) {
    if (!isTag(tag)) return;
    this.laid.delete(tag);
    this.toOthers(walker, ['take', walker.id, tag]);
  }

  wear(walker, gear) {
    if (!isGear(gear)) return;
    walker.gear = gear;
    this.toOthers(walker, ['gear', walker.id, gear]);
  }

  setPace(walker, pace) {
    if (!isNumber(pace) || pace < 0 || pace > FASTEST) return;
    walker.pace = pace;
    this.setClock();
  }

  /** `turn` says who has been awake longest, and is 0 for those away. */
  setAwake(walker, isAwake) {
    if (!!walker.turn === !!isAwake) return;
    walker.turn = isAwake ? this.nextTurn++ : 0;

    this.toAll(['turn', walker.id, walker.turn]);
    this.setClock();
    if (isAwake) this.showEverybody(walker);
  }

  /** Whoever comes first brings the time with them. */
  startClock(day) {
    if (this.day !== null || !isNumber(day) || Math.abs(day) > 1e6) return;
    this.day = day;
    this.setAt = this.now();
    this.tellTime();
  }

  passOn(walker, kind, said) {
    if (!SAID.has(kind) || JSON.stringify(said).length > LONGEST_SAID) return;
    this.toOthers(walker, [kind, walker.id, ...said], true);
  }
}

const HEARD = {
  opened: (room, walker, keys) => room.open(walker, keys),
  works: (room, walker, some) => room.work(walker, some),
  lay: (room, walker, tag, thing) => room.lay(walker, tag, thing),
  take: (room, walker, tag) => room.take(walker, tag),
  gear: (room, walker, gear) => room.wear(walker, gear),
  pace: (room, walker, pace) => room.setPace(walker, pace),
  awake: (room, walker, isAwake) => room.setAwake(walker, isAwake),
  day: (room, _, day) => room.startClock(day),
  say: (room, walker, kind, ...said) => room.passOn(walker, kind, said),
};

export class Rooms {
  all = new Map();
  kept = 0;

  /** The room of a world, or null if there can be no such world. */
  of(address) {
    if (!ADDRESS.test(address)) return null;
    const room = this.all.get(address) ?? new Room({ hasSpace: () => this.kept < MOST_KEPT });

    this.all.delete(address);
    this.forgetLongestUnvisited();
    this.all.set(address, room);
    return room;
  }

  forgetLongestUnvisited() {
    this.kept = [...this.all.values()].reduce((sum, room) => sum + room.size, 0);
    for (const [address, room] of this.all) {
      if (!this.isCrowded()) return;
      if (room.walkers.size) continue;
      this.all.delete(address);
      this.kept -= room.size;
    }
  }

  isCrowded() { return this.all.size >= MOST_ROOMS || this.kept > MOST_KEPT * .8; }
}
