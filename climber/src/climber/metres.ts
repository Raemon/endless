import type { Vec3 } from "@/engine/view";
import { EYE_HEIGHT, type Spot } from "@/lib/world";
import { PA, type Point } from "./pa";

/** How long a block is to the climber, so that their eye is as high over the ground as the worlds are laid out for. */
export const METRES_PER_BLOCK = PA.TUNE.eyeStand / EYE_HEIGHT;

/** The rig is y up and the world z up. Swapping the two mirrors space, as the world's own axes are mirrored. */
export function toMetres({ x, y, z }: Spot): Point {
  return { x: x * METRES_PER_BLOCK, y: z * METRES_PER_BLOCK, z: y * METRES_PER_BLOCK };
}

export function toBlocks({ x, y, z }: Point): Spot {
  return { x: x / METRES_PER_BLOCK, y: z / METRES_PER_BLOCK, z: y / METRES_PER_BLOCK };
}

/** A place in the world's blocks as the engine takes them. */
export function toBlockSpot(at: Point): Vec3 {
  const { x, y, z } = toBlocks(at);
  return [x, y, z];
}

/** The rig's yaw 0 looks along −z and turns the other way from the world's. */
export function toRigYaw(yaw: number): number {
  return -yaw - Math.PI / 2;
}
/** The turn is its own inverse. */
export const toWorldYaw = toRigYaw;
