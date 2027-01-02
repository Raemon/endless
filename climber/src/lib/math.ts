export function clamp(value: number, lowest: number, highest: number): number {
  return Math.max(lowest, Math.min(highest, value));
}

type Spot = { x: number; y: number; z: number };
export function distance(a: Spot, b: Spot): number {
  return Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
}

export function easeInOut(amount: number): number {
  return amount * amount * (3 - 2 * amount);
}

export function lerp(from: number, to: number, amount: number): number {
  return from + (to - from) * amount;
}

/** The unsigned angle between two directions, in radians, at most π. */
export function angleBetween(a: number, b: number): number {
  return Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b)));
}

/** The value moved toward a target, by no more than `most`. */
export function approach(value: number, target: number, most: number): number {
  return Math.abs(target - value) <= most ? target : value + Math.sign(target - value) * most;
}

/** From 0 at `low` to 1 at `high`, eased at both ends. */
export function smoothstep(low: number, high: number, value: number): number {
  return easeInOut(clamp((value - low) / (high - low), 0, 1));
}

/** The value brought nearer a target by the same share each second, whatever the frame rate. */
export function easeToward(value: number, target: number, rate: number, seconds: number): number {
  return value + (target - value) * (1 - Math.exp(-rate * seconds));
}

/** Between where something is not so and where it is, how far along it comes to be: halved so often, and never short of it. */
export function whereFirst(isSo: (at: number) => boolean, not: number, so: number, halvings = 8): number {
  for (let halving = 0; halving < halvings; halving++) {
    const middle = (not + so) / 2;
    if (isSo(middle)) so = middle;
    else not = middle;
  }
  return so;
}
