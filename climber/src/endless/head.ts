import { distance, lerp } from "@/lib/math";
import type { Point, RigWorld } from "../climber/pa";
import type { Ground } from "./ground";

/** This much about the eye is kept clear of rock as it is drawn, in metres: twice as far off as the corners of the page's near plane. */
export const HEAD = 0.2;
/** And this much of what people built, where walls stand close: a little more than what is drawn needs. */
export const BUILT = 0.13;
/** A head is moved no further than this at once, so that it never comes out on the far side of a stone. */
const STRIDE = 0.1;
/** How far the eye leans aside from what people built, and how fast, in metres a second. */
const MOST_LEAN = 0.2;
const LEANS_A_SECOND = 0.7;

/** Brings the eye from where the body has it as near to where it would be as rock allows. */
export function keepOffRock({ skin, floor }: Ground, spot: Point, from: Point) {
  const [dx, dy, dz] = [spot.x - from.x, spot.y - from.y, spot.z - from.z];
  const strides = Math.max(1, Math.ceil(Math.hypot(dx, dy, dz) / STRIDE));
  Object.assign(spot, { x: from.x, y: from.y, z: from.z });
  for (let i = 0; i < strides; i++) {
    spot.x += dx / strides;
    spot.y += dy / strides;
    spot.z += dz / strides;
    skin.clear(spot, HEAD, 0);
    spot.y = Math.max(spot.y, floor(spot.x, spot.z, spot.y) + HEAD / 2);
  }
}

/** Keeps a camera behind them off whatever is drawn. */
export function keepCameraOff({ skin, floor }: Ground, spot: Point) {
  skin.clear(spot, HEAD, BUILT);
  spot.y = Math.max(spot.y, floor(spot.x, spot.z, spot.y) + HEAD / 2);
}

/** How the eye leans aside from what people built. Bodies pass through the lesser parts of that, sills and shelves and panes, and then the eye
 * goes through with them: it leans only so far and only so fast, for a view that is in a shelf for a moment is better than one that leaps. */
export class Lean {
  private readonly by = { x: 0, y: 0, z: 0 };

  constructor(private readonly ground: Ground) {}

  apply(spot: Point, seconds: number) {
    const { by } = this;
    const wanted = this.wanted(spot);
    const far = distance(wanted, by);
    const share = far > 0 ? Math.min(1, (LEANS_A_SECOND * seconds) / far) : 0;
    Object.assign(by, { x: lerp(by.x, wanted.x, share), y: lerp(by.y, wanted.y, share), z: lerp(by.z, wanted.z, share) });
    Object.assign(spot, { x: spot.x + by.x, y: spot.y + by.y, z: spot.z + by.z });
  }

  reset() {
    Object.assign(this.by, UPRIGHT);
  }

  /** The nearest way out, unless that is on the other side of something than they lean to already. */
  private wanted(spot: Point): Point {
    const { by } = this;
    const nearest = this.wayOut(spot, UPRIGHT);
    if (nearest && dot(nearest, by) >= 0) return nearest;
    return this.wayOut(spot, by) ?? nearest ?? UPRIGHT;
  }

  /** How far from a spot it is clear, looked for from so far beside it; nothing if that is too far. */
  private wayOut(spot: Point, beside: Point): Point | null {
    const at = { x: spot.x + beside.x, y: spot.y + beside.y, z: spot.z + beside.z };
    if (!this.ground.skin.clear(at, HEAD, BUILT)) return null;
    return distance(at, spot) > MOST_LEAN ? null : { x: at.x - spot.x, y: at.y - spot.y, z: at.z - spot.z };
  }
}
const UPRIGHT: Point = { x: 0, y: 0, z: 0 };
const dot = (a: Point, b: Point) => a.x * b.x + a.y * b.y + a.z * b.z;

/** Where a camera may stand is asked no further off than this, in metres. What the crosshair is on is, and for that the boxes will do. */
const NEAR_BY = 8;

/** What stops a line of sight: what stops a body, and near by whatever is drawn. */
export const sightIn = (ground: Ground): Pick<RigWorld, "raycast"> => ({
  raycast(...way) {
    const [x, y, z, dx, dy, dz] = way;
    const met = ground.raycast(...way);
    const open = Math.hypot(dx, dy, dz) < NEAR_BY ? ground.skin.along(x, y, z, dx, dy, dz) : 1;
    return open < 1 ? Math.min(met, open) : met;
  },
});
