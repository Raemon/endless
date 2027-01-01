import type { Point, RigWorld } from "../climber/pa";
import type { Ground } from "./ground";

/** This much about the eye is kept clear of rock as it is drawn, in metres: twice as far off as the corners of the page's near plane. */
export const HEAD = 0.2;
/** And this much of what people built, where walls stand close: a little more than what is drawn needs. */
export const BUILT = 0.13;
/** It begins to give way when the body's own eye is so many times nearer. */
const GIVES_WAY = 2.5;
/** What the eye stops short of when it would go through something built. */
const SHORT = 0.01;
/** A head is moved no further than this at once, so that it never comes out on the far side of a stone. */
const STRIDE = HEAD * 0.75;

/** Brings the eye from where the body has it as near to where it would be as what is drawn allows. The body passes through the lesser
 * parts of what people build, sills and mouldings and panes: where it is about to, the eye gives way, and goes through with it rather
 * than being thrown from one side to the other. */
export function keepOut(ground: Ground, spot: Point, from?: Point) {
  const built = from ? Math.min(BUILT, ground.skin.offBuilt(from, BUILT) * GIVES_WAY) : BUILT;
  moveClear(ground, spot, from ?? spot, built);
}

function moveClear({ skin, floor }: Ground, spot: Point, from: Point, built: number) {
  const [dx, dy, dz] = [spot.x - from.x, spot.y - from.y, spot.z - from.z];
  const strides = Math.max(1, Math.ceil(Math.hypot(dx, dy, dz) / STRIDE));
  Object.assign(spot, { x: from.x, y: from.y, z: from.z });
  for (let i = 0; i < strides; i++) {
    const open = built < BUILT ? openFor(skin.along(spot.x, spot.y, spot.z, dx / strides, dy / strides, dz / strides), STRIDE) : 1;
    spot.x += (dx / strides) * open;
    spot.y += (dy / strides) * open;
    spot.z += (dz / strides) * open;
    skin.clear(spot, HEAD, built);
    spot.y = Math.max(spot.y, floor(spot.x, spot.z, spot.y) + HEAD / 2);
  }
}

/** How much of a way to go that is open so far. */
const openFor = (open: number, long: number) => (open < 1 ? Math.max(0, open - SHORT / long) : 1);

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
