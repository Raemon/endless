// How a body stands, as bytes: when, where and doing what, then its joints. server/rooms.js reads where, and how much detail follows.
const MODES = ['loco', 'hang', 'mantle', 'wallrun', 'swim', 'dead', 'sit'];
const ONLY_WHERE = 0, WITH_BODY = 1, WITH_FINGERS = 2;
const HEAD_BYTES = 32, LOOSE_BYTES = 10, TURN_BYTES = 4;
const HALF_MM = 2000, FARTHEST = 1e8;

/** Which loose joint is which, in the order below. */
const CHEST = 0, PELVIS = 1, SKULL = 2, FEET = [5, 8], FIRST_OF_HANDS = 9, LEFT_HAND = 9, RIGHT_HAND = 12;

/** The joints that are sent, in the same order for everybody: those that hang from nothing, with where they are, and those that only turn on another. */
const joints = once(() => {
  const { body: B, hands: H, climbers } = body.figure, kit = climbers.active;
  return {
    loose: [B.chest, B.pelvis, B.head, ...B.legs.flatMap(g => [g.thigh, g.shin, g.foot]), ...H.hands.flatMap(h => [h.hand, h.fore, h.upper])],
    turning: [...H.hands.flatMap(fingersOf), kit.tail, kit.sash, kit.rack, kit.pack, kit.neck, ...kit.legs.flatMap(l => [l.thigh, l.shin])],
  };
});

function fingersOf(hand) {
  const all = [];
  hand.inner.traverse(o => { if (o.isGroup && o !== hand.inner) all.push(o); });
  return all;
}

const postureSize = detail => HEAD_BYTES + (detail >= WITH_BODY ? joints().loose.length * LOOSE_BYTES : 0) + (detail >= WITH_FINGERS ? joints().turning.length * TURN_BYTES : 0);

/* ---- A turn in four bytes: the largest of its four parts is left out, for the others say what it was ---- */

function largestOf(parts) {
  let big = 0;
  for (let i = 1; i < 4; i++) if (abs(parts[i]) > abs(parts[big])) big = i;
  return big;
}

function writeTurn(v, at, { x, y, z, w }) {
  const parts = [x, y, z, w], big = largestOf(parts), sign = parts[big] < 0 ? -1 : 1;
  let bits = big;
  parts.forEach((part, i) => { if (i !== big) bits = bits * 1024 + clamp(round((part * sign * Math.SQRT2 + 1) * 511.5), 0, 1023); });
  v.setUint32(at, bits);
}

function readTurn(v, at) {
  let bits = v.getUint32(at), sum = 0;
  const big = bits >>> 30, parts = [0, 0, 0, 0];
  for (let i = 3; i >= 0; i--) {
    if (i === big) continue;
    parts[i] = ((bits & 1023) / 511.5 - 1) * Math.SQRT1_2;
    sum += parts[i] ** 2;
    bits >>>= 10;
  }
  parts[big] = sqrt(max(0, 1 - sum));
  return new THREE.Quaternion(...parts);
}

/* ---- Writing ---- */

function posture(detail) {
  const v = new DataView(new ArrayBuffer(postureSize(detail)));
  writeWhereabouts(v, detail);
  if (detail >= WITH_BODY) writeLoose(v);
  if (detail >= WITH_FINGERS) writeTurning(v);
  return v.buffer;
}

function writeWhereabouts(v, detail) {
  const { x, y, z } = limb.pos;
  [x, y, z].forEach((n, i) => v.setFloat64(i * 8, n));
  v.setUint32(24, performance.now());
  v.setUint8(28, MODES.indexOf(me.sit ? 'sit' : limb.mode));
  v.setUint8(29, detail);
  v.setInt16(30, round(angTo(0, me.yaw) * 10000));
}

const spotNow = new Vector3(), turnNow = new THREE.Quaternion();

/** A body that tumbles is turned as a whole, by its root: what is sent has that worked in. */
function writeLoose(v) {
  const { body: B, hands: H } = body.figure;
  joints().loose.forEach((o, i) => {
    const { quaternion, position } = i < FIRST_OF_HANDS ? B.root : H.root, at = HEAD_BYTES + i * LOOSE_BYTES;
    spotNow.copy(o.position).applyQuaternion(quaternion).add(position).sub(limb.pos);
    spotNow.toArray().forEach((d, k) => v.setInt16(at + k * 2, clamp(round(d * HALF_MM), -32767, 32767)));
    writeTurn(v, at + 6, turnNow.copy(quaternion).multiply(o.quaternion));
  });
}

function writeTurning(v) {
  joints().turning.forEach((o, i) => writeTurn(v, postureSize(WITH_BODY) + i * TURN_BYTES, o.quaternion));
}

/* ---- Reading ---- */

/** What came, or null if it is no posture. */
function readPosture(v) {
  if (v.byteLength < HEAD_BYTES || v.byteLength !== postureSize(v.getUint8(29))) return null;
  const detail = v.getUint8(29), [x, y, z] = [0, 8, 16].map(at => v.getFloat64(at));
  if (![x, y, z].every(n => abs(n) < FARTHEST)) return null;

  return {
    x, y, z, sentAt: v.getUint32(24), mode: MODES[v.getUint8(28)], yaw: v.getInt16(30) / 10000,
    loose: detail >= WITH_BODY ? joints().loose.map((_, i) => readLoose(v, HEAD_BYTES + i * LOOSE_BYTES)) : null,
    turning: detail >= WITH_FINGERS ? joints().turning.map((_, i) => readTurn(v, postureSize(WITH_BODY) + i * TURN_BYTES)) : null,
  };
}

const readLoose = (v, at) => ({ at: new Vector3(v.getInt16(at), v.getInt16(at + 2), v.getInt16(at + 4)).divideScalar(HALF_MM), turn: readTurn(v, at + 6) });
