import { PA, type RigBox, type RigLedge } from "../climber/pa";

/** How high the open ground is under (x, z), for a body whose feet are at y. */
export type Floor = (x: number, z: number, y: number) => number;

/** A box as the rig's hash keeps it; `ledgesAt` says which state of the world its ledges were worked out for. */
type Kept = RigBox & { st: number; ledges?: RigLedge[]; ledgesAt?: number };
type Hash = { _insert(b: RigBox): void; _unindex(b: RigBox): void };

/** What a ray or a body meets when it meets the hills themselves. */
const HILL = { solid: true, thin: false, noLedge: true, kind: "hill" } as RigBox;
/** A ledge this near the ground has no room for a hand under it. */
const BURIED = 0.12;
const RAY_STEP = 0.6;
const MOST_RAY_STEPS = 30;

/** Smooth hills with boxes standing on them: rock where the hills are too steep to walk, and whatever people built.
 * Ledges are worked out only for boxes a hand comes near. */
export class Ground extends PA.World {
  private state = 1;

  constructor(readonly floor: Floor) {
    super();
    this.killY = -900;
  }

  /** Adds boxes given as [x0, y0, z0, x1, y1, z1, how solid] (1 all through, 2 to hands and feet, 3 with no holds). */
  addBoxes(all: Float64Array): RigBox[] {
    const boxes: RigBox[] = [];
    for (let i = 0; i < all.length; i += 7) {
      const how = all[i + 6];
      const box = {
        x0: all[i], y0: all[i + 1], z0: all[i + 2], x1: all[i + 3], y1: all[i + 4], z1: all[i + 5],
        solid: true, thin: how === 2, noLedge: how === 3, kind: "wall", st: 0,
      } as Kept;
      (this as unknown as Hash)._insert(box);
      boxes.push(box);
    }
    this.state++;
    return boxes;
  }

  take(boxes: RigBox[]) {
    for (const box of boxes) (this as unknown as Hash)._unindex(box);
    this.state++;
  }

  override blocked(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number): RigBox | null {
    const met = super.blocked(x0, y0, z0, x1, y1, z1);
    return met ?? (this.floor((x0 + x1) / 2, (z0 + z1) / 2, y1) > y0 + 0.02 ? HILL : null);
  }

  override raycast(...[x, y, z, dx, dy, dz, info]: Parameters<InstanceType<typeof PA.World>["raycast"]>): number {
    const met = super.raycast(x, y, z, dx, dy, dz, info);
    const steps = Math.min(MOST_RAY_STEPS, Math.ceil(Math.hypot(dx, dy, dz) / RAY_STEP));
    const last = Math.min(1, met);
    const under = (t: number) => y + dy * t - this.floor(x + dx * t, z + dz * t, y + dy * t);
    let before = under(0);
    if (before < 0) return met;
    for (let i = 1; i <= steps; i++) {
      const t = (last * i) / steps;
      const now = under(t);
      if (now < 0) {
        if (info) info.box = HILL;
        return t - ((last / steps) * -now) / (before - now);
      }
      before = now;
    }
    return met;
  }

  override ledgesNear(x: number, z: number, r: number, out: RigLedge[], y0: number, y1: number): RigLedge[] {
    out.length = 0;
    for (const box of this.query(x - r, y0 - 0.01, z - r, x + r, y1 + 0.01, z + r, this.near) as Kept[]) {
      if (box.noLedge || box.y1 < y0 || box.y1 > y1) continue;
      if (box.ledgesAt !== this.state) {
        box.ledges = this._ledgesOf(box).filter((l) => this.isClear(l));
        box.ledgesAt = this.state;
      }
      out.push(...box.ledges!);
    }
    return out;
  }
  private readonly near: RigBox[] = [];

  private isClear({ alongZ, e, lo, hi, y, nx, nz }: RigLedge): boolean {
    const mid = (lo + hi) / 2;
    const [x, z] = alongZ ? [e, mid] : [mid, e];
    return this.floor(x + nx * 0.15, z + nz * 0.15, y) < y - BURIED;
  }
}
