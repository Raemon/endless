import type { Point, RigWorld } from "../climber/pa";
import type { Ground } from "./ground";

/** This much about the eye is kept clear of rock as it is drawn, in metres: twice as far off as the corners of the page's near plane. */
export const HEAD = 0.2;
/** A head is moved no further than this at once, so that it never comes out on the far side of a stone. */
const STRIDE = HEAD * 0.75;

/** Brings the eye from a spot that is clear as near to where it would be as what is drawn allows. */
export function keepOut({ skin, floor }: Ground, spot: Point, from: Point = spot) {
  const [dx, dy, dz] = [spot.x - from.x, spot.y - from.y, spot.z - from.z];
  const strides = Math.max(1, Math.ceil(Math.hypot(dx, dy, dz) / STRIDE));
  Object.assign(spot, { x: from.x, y: from.y, z: from.z });
  for (let i = 0; i < strides; i++) {
    spot.x += dx / strides;
    spot.y += dy / strides;
    spot.z += dz / strides;
    skin.clear(spot, HEAD);
    spot.y = Math.max(spot.y, floor(spot.x, spot.z, spot.y) + HEAD / 2);
  }
}

/** Where a camera may stand is asked no further off than this, in metres. What the crosshair is on is, and for that the boxes will do. */
const NEAR_BY = 8;

/** What stops a line of sight: what stops a body, and near by rock as it is drawn. */
export const sightIn = (ground: Ground): Pick<RigWorld, "raycast"> => ({
  raycast(...way) {
    const [x, y, z, dx, dy, dz] = way;
    const met = ground.raycast(...way);
    const open = Math.hypot(dx, dy, dz) < NEAR_BY ? ground.skin.along(x, y, z, dx, dy, dz) : 1;
    return open < 1 ? Math.min(met, open) : met;
  },
});
