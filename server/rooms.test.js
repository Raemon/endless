import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Room, Rooms } from './rooms.js';

let clock = 0;
const newRoom = () => { clock = 0; return new Room({ now: () => clock }); };

function meet(room) {
  const got = [], id = room.join(data => got.push(Buffer.isBuffer(data) ? data : JSON.parse(data)));
  const say = (...word) => room.hear(id, word), of = kind => got.filter(word => word[0] === kind);
  say('pace', .01);
  say('awake', true);
  return { id, got, say, of, poses: () => got.filter(Buffer.isBuffer) };
}

function poseAt(x, z) {
  const pose = Buffer.alloc(330, 1);
  pose.writeDoubleBE(x, 0);
  pose.writeDoubleBE(z, 16);
  return pose;
}

test('what one opens is told to the others and to whoever comes later', () => {
  const room = newRoom(), a = meet(room), b = meet(room);
  a.say('works', [['1,2', [0, 1]]]);
  a.say('opened', ['1,2', '1,2', 5, 'nonsense', '1,2take1.0,-2.0,3.5']);
  assert.deepEqual(b.of('opened'), [['opened', a.id, ['1,2', '1,2take1.0,-2.0,3.5']]]);
  assert.equal(a.of('opened').length, 0);

  const late = meet(room);
  assert.deepEqual(late.of('opened')[0][2], ['1,2', '1,2take1.0,-2.0,3.5']);
  assert.equal(late.of('works').length, 0, 'what is open need not be worked');
});

test('two who turn the same thing at once both hear the same last turn', () => {
  const room = newRoom(), a = meet(room), b = meet(room);
  a.say('works', [['1,2', [1, 0]]]);
  b.say('works', [['1,2', [0, 1]]]);
  assert.deepEqual(a.of('works').at(-1), b.of('works').at(-1));
});

test('many half-turned puzzles come in few words', () => {
  const room = newRoom(), a = meet(room);
  for (let i = 0; i < 1000; i++) a.say('works', [[`${i},0`, [1]]]);
  assert.equal(meet(room).of('works').length, 5);
});

test('time is brought by the first, passes at the mean pace, and stands still when all are away', () => {
  const room = newRoom(), a = meet(room);
  a.say('day', .5);
  const b = meet(room);
  b.say('day', 9);
  b.say('pace', .03);

  clock = 10_000;
  assert.ok(Math.abs(room.today() - .7) < 1e-9);
  a.say('awake', false);
  b.say('awake', false);
  clock = 99_000;
  assert.ok(Math.abs(room.today() - .7) < 1e-9);
});

test('whoever wakes again has been awake the shortest', () => {
  const room = newRoom(), a = meet(room), b = meet(room);
  a.say('awake', false);
  a.say('awake', true);
  assert.ok(room.walkers.get(a.id).turn > room.walkers.get(b.id).turn);
});

test('a taken thing is gone, even one the server had forgotten', () => {
  const room = newRoom(), a = meet(room), b = meet(room);
  a.say('lay', 'p', [1, 2, 3, 4, [1, 0, 0]]);
  b.say('take', 'p');
  b.say('take', 'q');
  assert.equal(a.of('take').length, 2);
  assert.equal(meet(room).of('lay').length, 0);
});

test('what lies about is forgotten after a while', () => {
  const room = newRoom(), a = meet(room);
  a.say('lay', 'p', [1, 2, 3, 4, [1, 0, 0]]);
  assert.equal(meet(room).of('lay').length, 1);
  clock = 1e6;
  assert.equal(meet(room).of('lay').length, 0);
});

test('a posture goes whole to those near, and seldom and small to those far or away', () => {
  const room = newRoom(), a = meet(room), near = meet(room), far = meet(room), away = meet(room);
  room.passOnPose(near.id, poseAt(10, 0));
  room.passOnPose(far.id, poseAt(5000, 0));
  room.passOnPose(away.id, poseAt(0, 0));
  away.say('awake', false);
  for (const w of [near, far, away]) w.got.length = 0;

  for (let i = 0; i < 10; i++) { clock += 100; room.passOnPose(a.id, poseAt(0, 0)); }
  assert.equal(near.poses().length, 10);
  assert.equal(near.poses()[0].readUInt32LE(0), a.id);
  assert.ok(far.poses().length <= 1 && far.poses().every(p => p.length === 34 && p[33] === 0));
  assert.ok(away.poses().length <= 1);
});

test('someone new sees those who are away', () => {
  const room = newRoom(), a = meet(room);
  room.passOnPose(a.id, poseAt(1, 2));
  a.say('awake', false);
  assert.equal(meet(room).poses()[0].length, 334);
});

test('nonsense is passed over', () => {
  const room = newRoom(), a = meet(room), b = meet(room), before = b.got.length;
  const nonsense = [null, 5, [], ['opened', 4], ['works', 4], ['works', [['1,2', 'no'], 7]], ['lay', 'k', [1]], ['pace', 1e9], ['pace', 'x'], ['gear', 'x'],
    ['say', 5], ['say', 'opened', ['1,2']], ['say', 'herd', 'x'.repeat(5000)], ['toString'], ['what']];
  for (const word of nonsense) room.hear(a.id, word);
  assert.equal(b.got.length, before);
});

test('only an address has a room, and it is there on coming back', () => {
  const rooms = new Rooms();
  assert.equal(rooms.of('nope'), null);
  assert.equal(rooms.of('w7.r80'), rooms.of('w7.r80'));
  assert.notEqual(rooms.of('w7'), rooms.of('w8'));
});
