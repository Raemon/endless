/** Small vector and rotation sums for posing a skeleton of boxes in the world: x east, y south, z up. */

export type V3 = [number, number, number];
/** A rotation as a unit quaternion: x, y, z, then w. */
export type Quat = [number, number, number, number];
/** Three unit directions at right angles, each a column of a rotation. */
export type Basis = [V3, V3, V3];

export function sub(a: V3, b: V3): V3 {
  return [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
}

export function scale(a: V3, by: number): V3 {
  return [a[0] * by, a[1] * by, a[2] * by];
}

/** `a` plus each of `terms`' direction times its amount. */
export function offset(a: V3, ...terms: [V3, number][]): V3 {
  const out: V3 = [...a];
  for (const [direction, amount] of terms) {
    out[0] += direction[0] * amount;
    out[1] += direction[1] * amount;
    out[2] += direction[2] * amount;
  }
  return out;
}

export function dot3(a: V3, b: V3): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

export function cross(a: V3, b: V3): V3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}

export function length3(a: V3): number {
  return Math.hypot(a[0], a[1], a[2]);
}

export function normalize(a: V3): V3 {
  const size = length3(a) || 1;
  return [a[0] / size, a[1] / size, a[2] / size];
}

export function mix3(a: V3, b: V3, amount: number): V3 {
  return [a[0] + (b[0] - a[0]) * amount, a[1] + (b[1] - a[1]) * amount, a[2] + (b[2] - a[2]) * amount];
}

/** A direction turned by `angle` toward `other`, in the plane they share: both must be unit and at right angles. */
export function turnToward(direction: V3, other: V3, angle: number): V3 {
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  return [direction[0] * c + other[0] * s, direction[1] * c + other[1] * s, direction[2] * c + other[2] * s];
}

/** The rotation whose columns are `basis`, which must be right-handed. */
export function quatOf([a, b, c]: Basis): Quat {
  const [m00, m10, m20] = a;
  const [m01, m11, m21] = b;
  const [m02, m12, m22] = c;
  const trace = m00 + m11 + m22;
  let q: Quat;
  if (trace > 0) {
    const s = Math.sqrt(trace + 1) * 2;
    q = [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, s / 4];
  } else if (m00 > m11 && m00 > m22) {
    const s = Math.sqrt(1 + m00 - m11 - m22) * 2;
    q = [s / 4, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s];
  } else if (m11 > m22) {
    const s = Math.sqrt(1 + m11 - m00 - m22) * 2;
    q = [(m01 + m10) / s, s / 4, (m12 + m21) / s, (m02 - m20) / s];
  } else {
    const s = Math.sqrt(1 + m22 - m00 - m11) * 2;
    q = [(m02 + m20) / s, (m12 + m21) / s, s / 4, (m10 - m01) / s];
  }
  return normalizeQuat(q);
}

export function basisOf([x, y, z, w]: Quat): Basis {
  return [
    [1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w)],
    [2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w)],
    [2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y)],
  ];
}

function normalizeQuat(q: Quat): Quat {
  const size = Math.hypot(...q) || 1;
  return [q[0] / size, q[1] / size, q[2] / size, q[3] / size];
}

/** A right-handed basis whose second column is `forward` and whose third is as near `back` as it can be. */
export function basisFacing(forward: V3, back: V3): Basis {
  const y = normalize(forward);
  const x = normalize(cross(y, back));
  return [x, y, cross(x, y)];
}
