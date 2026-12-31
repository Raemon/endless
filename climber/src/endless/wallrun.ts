import { PA, type RigInput, type RigPlayer, type WallRun } from "../climber/pa";
import type { Ground, RunFace } from "./ground";

const T = PA.TUNE;

/** Rock is run along a little way off, or every lump on it would trip them. */
const OFF_ROCK = 0.12;
/** At the end of one face they go on along the next, if it is turned no more than this and stands no further in or out. */
const BENDS = 0.45;
const STEPS_OVER = 0.45;
/** A face lower than this over where they jumped from is there to be got onto. */
const LEAST_HEIGHT = 1.9;

/** The rig runs along walls that face north, south, east or west. This is the same run along the bare faces of a cliff,
 * which face anyhow: how far off the face beside them is, and how their run starts on it. */
export function faceBeside({ pos }: RigPlayer, ground: Ground, reach: number, now?: RunFace): { face: RunFace; gap: number; hip: boolean } | null {
  let best: { face: RunFace; gap: number; hip: boolean } | null = null;
  for (const face of ground.facesNear(pos.x, pos.z, T.halfW + reach + STEPS_OVER)) {
    const along = (pos.x - face.x) * face.ax + (pos.z - face.z) * face.az;
    const gap = (pos.x - face.x) * face.nx + (pos.z - face.z) * face.nz - T.halfW - OFF_ROCK;
    if (along < 0 || along > face.long || gap > reach || gap < -STEPS_OVER) continue;
    if (face.y0 > pos.y + 0.6 || face.y1 < pos.y + 0.45) continue;
    if (now && face !== now && face.nx * now.nx + face.nz * now.nz < Math.cos(BENDS)) continue;
    if (!best || Math.abs(gap) < Math.abs(best.gap)) best = { face, gap, hip: face.y1 > pos.y + 0.95 };
  }
  return best;
}

export function startRun(climber: RigPlayer, ground: Ground, input: RigInput): WallRun | null {
  const { vel, pos } = climber;
  const speed = Math.hypot(vel.x, vel.z);
  if (climber.wrCool > 0 || input.mz <= 0 || climber.crouched || vel.y < -11 || speed < T.wrMinSpeed || climber.airTime < 0.06) return null;
  const beside = faceBeside(climber, ground, T.wrReach);
  if (!beside?.hip || climber.lastWall === beside.face.key) return null;
  const { face } = beside;
  const into = -(vel.x * face.nx + vel.z * face.nz) / speed;
  const way = Math.sign(vel.x * face.ax + vel.z * face.az) || 1;
  const [ax, az] = [face.ax * way, face.az * way];
  const along = vel.x * ax + vel.z * az;
  if (into < -0.25 || into > 0.8 || along < T.wrMinSpeed * 0.85 || climber.fh.x * ax + climber.fh.z * az < 0.3) return null;
  if (face.y1 - Math.min(pos.y, climber.baseY ?? pos.y) < LEAST_HEIGHT) return null;
  const side = climber.rt.x * face.nx + climber.rt.z * face.nz < 0 ? 1 : -1;
  return { nx: face.nx, nz: face.nz, ax, az, t: 0, key: face.key, side, release: 0, plane: 0, lifted: climber.jumping, face, at: onFace(climber, beside.gap, face) };
}

/** Keeps a run on the face that is beside them now, and says where that is in the rig's own terms: for a wall that
 * faces along x, its place along x where they are. Nothing if it has come to an end. */
export function stayOn(climber: RigPlayer, ground: Ground, run: WallRun & { face: RunFace }, reach: number): { plane: number; hip: boolean } | null {
  const beside = faceBeside(climber, ground, reach, run.face);
  if (!beside) return null;
  const { face, gap, hip } = beside;
  if (face !== run.face) {
    const way = Math.sign(run.ax * face.ax + run.az * face.az) || 1;
    Object.assign(run, { face, nx: face.nx, nz: face.nz, ax: face.ax * way, az: face.az * way, key: face.key });
  }
  run.at = onFace(climber, gap, face);
  const { pos } = climber;
  const plane = run.nx !== 0 ? pos.x - (gap + T.halfW) / run.nx : pos.z - (gap + T.halfW) / run.nz;
  return { plane, hip };
}

/** The spot on a face, as it is drawn, that is right beside them. */
function onFace({ pos }: RigPlayer, gap: number, { nx, nz }: RunFace) {
  const off = gap + T.halfW + OFF_ROCK;
  return { x: pos.x - nx * off, z: pos.z - nz * off };
}
