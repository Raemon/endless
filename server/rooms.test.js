import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Room, Rooms } from './rooms.js';

let clock = 0;
const meet = (room, away = false) => { const got = [], id = room.join(s => got.push(Buffer.isBuffer(s) ? s : JSON.parse(s))); if (!away) { room.hear(id, ['pace', .01]); room.hear(id, ['away', false]); } return { id, got, kinds: () => got.map(w => w[0]) }; };

test('what one opens is told to the others and to whoever comes later', () => {
  const r = new Room(), a = meet(r), b = meet(r); r.hear(a.id, ['work', '1,2', [0, 1]]); r.hear(a.id, ['opened', ['1,2', '1,2', 5, 'x'.repeat(99)]]);
  assert.deepEqual(b.got.at(-1), ['opened', a.id, ['1,2']]); assert.ok(!a.kinds().includes('opened')); const c = meet(r); assert.deepEqual(c.got.find(w => w[0] === 'opened'), ['opened', 0, ['1,2']]); assert.ok(!c.kinds().includes('work'), 'what is open need not be worked');
});
test('time is brought by the first, passes at the average pace, and stands still when all are away', () => {
  clock = 0; const r = new Room(() => clock), a = meet(r); r.hear(a.id, ['day', .5]); const b = meet(r); r.hear(b.id, ['day', 9]); r.hear(b.id, ['pace', .03]);
  clock = 10_000; assert.ok(Math.abs(r.today() - .7) < 1e-9); r.hear(a.id, ['away', true]); r.hear(b.id, ['away', true]); clock = 99_000; assert.ok(Math.abs(r.today() - .7) < 1e-9);
});
test('a thing laid down can be taken once, and is gone after a while', () => {
  clock = 0; const r = new Room(() => clock), a = meet(r), b = meet(r), lay = k => r.hear(a.id, ['lay', k, [1, 2, 3, 4, [1, 0, 0]]]); lay('p'); r.hear(b.id, ['take', 'p']); r.hear(b.id, ['take', 'p']);
  assert.equal(a.got.filter(w => w[0] === 'take').length, 1); lay('q'); assert.ok(meet(r).kinds().includes('lay')); clock = 1e6; assert.ok(!meet(r).kinds().includes('lay'));
});
test('nonsense is passed over', () => {
  const r = new Room(), a = meet(r), b = meet(r), n = b.got.length; for (const w of [null, 5, [], ['opened', 4], ['work', 'k', 'no'], ['lay', 'k', [1]], ['pace', 1e9], ['pace', 'x'], ['gear', 'x'], ['say', 5], ['what']]) r.hear(a.id, w); assert.equal(b.got.length, n);
});
test('a pose says whose it is', () => { const r = new Room(), a = meet(r), b = meet(r); r.pose(a.id, Buffer.alloc(40, 7)); const p = b.got.at(-1); assert.equal(p.readUInt32LE(0), a.id); assert.equal(p.length, 44); });
test('only an address has a room, and it is there on coming back', () => { const all = new Rooms(); assert.equal(all.of('nope'), null); assert.equal(all.of('w7.r80'), all.of('w7.r80')); assert.notEqual(all.of('w7'), all.of('w8')); });
