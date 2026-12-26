import type { CellBox } from "@/engine/quarters";

export type Spot = { x: number; y: number; z: number };

/** What walking asks about single blocks, by whole-number coordinates (z up). Unloaded blocks count as solid. */
export type VoxelQuery = {
  /** Solid as a body meets it: a cell holding only thin pieces is not (src/engine/quarters.ts `withoutThinPieces`). */
  isSolid(x: number, y: number, z: number): boolean;
  /** The boxes a body meets of the solid quarters of a cell (src/engine/quarters.ts), none where nothing solid is. */
  solidBoxesAt(x: number, y: number, z: number): CellBox[];
  isLiquid(x: number, y: number, z: number): boolean;
  isReady(x: number, y: number, z: number): boolean;
};

/** Where the eye is: z up, yaw 0 faces +x and turns toward +y, pitch up is positive. A roll tips its right side up.
 * The field of view is across the view's width; both are in radians, and by default the view is level and as wide as
 * `FIELD_OF_VIEW`. */
export type Camera = {
  x: number;
  y: number;
  z: number;
  yaw: number;
  pitch: number;
  roll?: number;
  fieldOfView?: number;
};

const FIELD_OF_VIEW = (2 * Math.PI) / 5;

export function fieldOfViewOf({ fieldOfView = FIELD_OF_VIEW }: Camera): number {
  return fieldOfView;
}

/** A spot on the view: across and up from −1 to 1 between its edges, and the view's size in CSS pixels. */
export type ScreenSpot = { across: number; up: number; width: number; height: number };

export const EYE_HEIGHT = 2.4;
const HEADING_STEP_RADIANS = Math.PI / 4;
export const PITCH_STEP_RADIANS = Math.PI / 12;
/** Just short of straight up or down, where looking would flip over. */
export const MOST_PITCH = Math.PI / 2 - 0.01;

export function yawOf(heading: number): number {
  return heading * HEADING_STEP_RADIANS;
}

export function nearestHeading(yaw: number): number {
  return Math.round(yaw / HEADING_STEP_RADIANS);
}
