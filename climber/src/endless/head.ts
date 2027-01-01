import type { Point, RigWorld } from "../climber/pa";
import type { Ground } from "./ground";

/** This much about the eye is kept clear of rock as it is drawn, in metres: twice as far off as the corners of the page's near plane. */
export const HEAD = 0.2;
/** And this much of what people built, where walls stand close: a little more than what is drawn needs. */
export const BUILT = 0.13;
/** A head is moved no further than this at once, so that it never comes out on the far side of a stone. */
const STRIDE = 0.1;

/** Brings the eye from where the body has it as near to where it would be as what is drawn allows, and no nearer than `built` to what people built. */
export function keepOut(ground: Ground, spot: Point, from = spot, built = BUILT) {
  const start = { ...from };
  ground.skin.clear(start, HEAD, built); // which side of a thing it is on is settled before anything sways it
  moveClear(ground, spot, start, built, from);
}

/** Moves a spot as far from a clear start as it is from `origin`. */
function moveClear({ skin, floor }: Ground, spot: Point, start: Point, built: number, origin: Point) {
  const [dx, dy, dz] = [spot.x - origin.x, spot.y - origin.y, spot.z - origin.z];
  const strides = Math.max(1, Math.ceil(Math.hypot(dx, dy, dz) / STRIDE));
  Object.assign(spot, { x: start.x, y: start.y, z: start.z });
  for (let i = 0; i < strides; i++) {
    spot.x += dx / strides;
    spot.y += dy / strides;
    spot.z += dz / strides;
    skin.clear(spot, HEAD, built);
    spot.y = Math.max(spot.y, floor(spot.x, spot.z, spot.y) + HEAD / 2);
  }
}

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
