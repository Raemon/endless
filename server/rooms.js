// What the people in one world share. A world is named by its address, so whoever opens the same address is in the same one.
// The server knows nothing of the game: it keeps what has been opened, how far each puzzle has been turned, what lies about
// and what time it is, and passes everything else on. All of it is in memory. Should it be lost, those who come back bring
// what they remember, which is the same things.

const MOST_WALKERS = 12, MOST_OPENED = 20_000, MOST_WORKS = 5_000, MOST_LAID = 200, MOST_KEPT = 500_000, LAID_FOR = 900_000;
/** How much of the day a second takes, at most: twice what the quickest of the Makers' tools does. */
const FASTEST = 2 / 13;

const isKey = k => typeof k === 'string' && k.length > 0 && k.length <= 80;
const isNumber = Number.isFinite;
const isState = v => isNumber(v) || (Array.isArray(v) && v.length <= 64 && v.every(isNumber));
const isThing = v => Array.isArray(v) && v.length === 5 && v.slice(0, 4).every(isNumber) && Array.isArray(v[4]) && v[4].length === 3 && v[4].every(isNumber);
const isGear = v => Array.isArray(v) && v.length === 6 && JSON.stringify(v).length < 300;

export class Room {
  walkers = new Map(); opened = new Set(); works = new Map(); laid = new Map();
  day = null; at = 0; pace = 0; next = 1;

  constructor(now = Date.now) { this.now = now; }
  get size() { return this.opened.size + this.works.size; }
  get isFull() { return this.walkers.size >= MOST_WALKERS; }

  /** The time of day now: it passes only while somebody is walking. */
  today() { return this.day === null ? null : this.day + (this.now() - this.at) / 1000 * this.pace; }
  /** Time goes as fast as those walking make it, on average: one who sits among four hurries it by a quarter. */
  setClock() {
    this.day = this.today(); this.at = this.now(); const up = [...this.walkers.values()].filter(w => !w.away);
    this.pace = up.length ? up.reduce((sum, w) => sum + w.pace, 0) / up.length : 0;
  }
  tellClock() { this.setClock(); this.toAll(['day', this.day, this.pace]); }

  join(send) {
    const id = this.next++, w = { id, send, away: true, pace: 0, gear: null }; for (const [k, l] of this.laid) if (l.until < this.now()) this.laid.delete(k);
    send(JSON.stringify(['world', id, this.today(), this.pace, [...this.walkers.values()].map(o => [o.id, o.gear, o.away])]));
    const opened = [...this.opened]; for (let i = 0; i < opened.length; i += 1000) send(JSON.stringify(['opened', 0, opened.slice(i, i + 1000)]));
    for (const [k, v] of this.works) send(JSON.stringify(['work', 0, k, v])); for (const [k, l] of this.laid) send(JSON.stringify(['lay', 0, k, l.thing]));
    send(JSON.stringify(['ready', 0])); this.walkers.set(id, w); this.toOthers(id, ['came', id]); return id;
  }
  leave(id) { if (!this.walkers.delete(id)) return; this.toAll(['went', id]); this.tellClock(); }

  toAll(word) { this.toOthers(null, word); }
  toOthers(id, word) { const s = Buffer.isBuffer(word) ? word : JSON.stringify(word); for (const w of this.walkers.values()) if (w.id !== id) w.send(s); }

  /** How somebody stands, which only the page can read, with who it is put in front. */
  pose(id, bytes) { if (bytes.length < 30 || bytes.length > 1000) return; const to = Buffer.allocUnsafe(bytes.length + 4); to.writeUInt32LE(id); bytes.copy(to, 4); this.toOthers(id, to); }

  /** `hasSpace` says whether the server can remember any more. Whatever is not understood is passed over. */
  hear(id, word, hasSpace = true) {
    const w = this.walkers.get(id); if (!w || !Array.isArray(word)) return; const [kind, a, b] = word;
    switch (kind) {
      case 'opened': { if (!Array.isArray(a) || !hasSpace) return; const fresh = [...new Set(a)].filter(k => isKey(k) && !this.opened.has(k)).slice(0, MOST_OPENED - this.opened.size); fresh.forEach(k => { this.opened.add(k); this.works.delete(k); }); if (fresh.length) this.toOthers(id, ['opened', id, fresh]); return; }
      case 'work': { if (!isKey(a) || !isState(b) || this.opened.has(a) || (!this.works.has(a) && (this.works.size >= MOST_WORKS || !hasSpace))) return; this.works.set(a, b); this.toOthers(id, ['work', id, a, b]); return; }
      case 'lay': { if (!isKey(a) || !isThing(b)) return; if (this.laid.size >= MOST_LAID) this.laid.delete(this.laid.keys().next().value); this.laid.set(a, { thing: b, until: this.now() + LAID_FOR }); this.toOthers(id, ['lay', id, a, b]); return; }
      case 'take': { if (this.laid.delete(a)) this.toOthers(id, ['take', id, a]); return; }
      case 'gear': { if (!isGear(a)) return; w.gear = a; this.toOthers(id, ['gear', id, a]); return; }
      case 'pace': { if (!isNumber(a) || a < 0 || a > FASTEST) return; w.pace = a; this.tellClock(); return; }
      case 'away': { w.away = !!a; this.toOthers(id, ['away', id, w.away]); this.tellClock(); return; }
      case 'day': { if (this.day !== null || !isNumber(a) || Math.abs(a) > 1e6) return; this.day = a; this.at = this.now(); this.tellClock(); return; } // whoever comes first brings the time with them
      case 'say': { if (typeof a === 'string' && a.length < 20) this.toOthers(id, [a, id, ...word.slice(2)]); } // for the others, and not to be remembered
    }
  }
}

/** Only these may be said through `say`, or somebody could speak for the server. */
export const SAID = new Set(['herd', 'kill', 'alarm', 'vine', 'strike', 'wind']);
const ADDRESS = /^w\d{1,10}(\.[a-z]\d{1,3}){0,12}$/;

export class Rooms {
  all = new Map();
  /** The room of a world, or nothing if there can be no such world. */
  of(address) {
    if (!ADDRESS.test(address)) return null; let r = this.all.get(address); if (r) this.all.delete(address); else r = new Room(); this.all.set(address, r); this.forget(); return r;
  }
  get size() { let n = 0; for (const r of this.all.values()) n += r.size; return n; }
  get hasSpace() { return this.kept < MOST_KEPT; }
  kept = 0;
  /** Lets go of the worlds nobody has been to for longest, when there are too many. */
  forget() {
    this.kept = this.size; for (const [k, r] of this.all) { if (this.all.size <= 1000 && this.kept < MOST_KEPT * .8) return; if (r.walkers.size || k === [...this.all.keys()].at(-1)) continue; this.all.delete(k); this.kept -= r.size; }
  }
}
