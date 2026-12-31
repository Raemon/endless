// The rig runs along walls that face along x or z. This finds it the bare faces of cliffs, which face anyhow.
import { PA, type RigPlayer, type WallAhead } from "../climber/pa";
import type { Faces, RunFace } from "./faces";

const T = PA.TUNE;

/** Rock is run along a little way off, or every lump on it would trip them. */
const OFF_ROCK = 0.12;
/** At the end of one face they go on along the next, if it is turned no more than this and stands no further in or out. */
const BENDS = 0.45;
const STEPS_OVER = 0.45;
/** Faces that lie further apart than this, from front to back, are of different walls. */
const SAME_WALL = 1.5;
/** A face lower than this over where they jumped from is there to be got onto. */
const LEAST_HEIGHT = 1.9;

type Beside = { face: RunFace; gap: number; hip: boolean };

export function wallAhead(climber: RigPlayer, faces: Faces): WallAhead | null {
  const beside = faceBeside(climber, faces, T.wrReach);
  if (!beside?.hip || isSameWall(beside.face, climber.lastWall)) return null;
  const { face } = beside;
  if (face.y1 - Math.min(climber.pos.y, climber.baseY ?? climber.pos.y) < LEAST_HEIGHT) return null;
  const { vel } = climber;
  const run = alongFace(climber, beside, vel.x, vel.z);
  return isRunAlong(climber, run) ? run : null;
}

/** Keeps a run on whatever face is beside them now. Nothing if it has come to an end. */
export function stayOnRock(climber: RigPlayer, faces: Faces, reach: number): { plane: number; hip: boolean } | null {
  const run = climber.wr!;
  const beside = faceBeside(climber, faces, reach, run.face);
  if (!beside) return null;
  Object.assign(run, alongFace(climber, beside, run.ax, run.az));
  return { plane: run.plane, hip: beside.hip };
}

/** A cliff is many faces, but one wall: nobody gets up it by leaping from each to the next. */
function isSameWall(face: RunFace, last: unknown): boolean {
  if (!last || typeof last !== "object") return false;
  const { x, z, nx, nz } = last as RunFace;
  const further = Math.abs((face.x - x) * nx + (face.z - z) * nz);
  return face.nx * nx + face.nz * nz > Math.cos(BENDS) && further < SAME_WALL;
}

function faceBeside({ pos }: RigPlayer, faces: Faces, reach: number, now?: RunFace): Beside | null {
  let best: Beside | null = null;
  for (const face of faces.near(pos.x, pos.z, T.halfW + reach + STEPS_OVER)) {
    const along = (pos.x - face.x) * face.ax + (pos.z - face.z) * face.az;
    const gap = (pos.x - face.x) * face.nx + (pos.z - face.z) * face.nz - T.halfW - OFF_ROCK;
    if (along < 0 || along > face.long || gap > reach || gap < -STEPS_OVER) continue;
    if (face.y0 > pos.y + 0.6 || face.y1 < pos.y + 0.45) continue;
    if (now && face.nx * now.nx + face.nz * now.nz < Math.cos(BENDS)) continue;
    if (!best || Math.abs(gap) < Math.abs(best.gap)) best = { face, gap, hip: face.y1 > pos.y + 0.95 };
  }
  return best;
}

/** A run on a face, whichever way along it is nearer to (x, z). */
function alongFace({ pos }: RigPlayer, { face, gap }: Beside, x: number, z: number): WallAhead {
  const { nx, nz } = face;
  const way = x * face.ax + z * face.az < 0 ? -1 : 1;
  const [off, offDrawn] = [gap + T.halfW, gap + T.halfW + OFF_ROCK];
  return {
    nx, nz, ax: face.ax * way, az: face.az * way, face, key: face,
    plane: nx !== 0 ? pos.x - off / nx : pos.z - off / nz, // where a wall square to x, or z, would be as far off
    at: { x: pos.x - nx * offDrawn, z: pos.z - nz * offDrawn },
  };
}

/** Whether they are running that way already, near enough, and looking there. */
function isRunAlong({ vel, fh }: RigPlayer, { nx, nz, ax, az }: WallAhead): boolean {
  const into = -(vel.x * nx + vel.z * nz) / Math.hypot(vel.x, vel.z);
  return into > -0.25 && into < 0.8 && vel.x * ax + vel.z * az > T.wrMinSpeed * 0.85 && fh.x * ax + fh.z * az > 0.3;
}
