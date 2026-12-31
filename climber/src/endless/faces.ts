/** A bare upright face of rock to run along: one end of its foot, the way along it and how long it is, the way it faces,
 * and from what height to what. */
export type RunFace = { x: number; z: number; ax: number; az: number; long: number; nx: number; nz: number; y0: number; y1: number };

/** Metres to a side of the squares they are kept by. */
const SQUARE = 8;

export class Faces {
  private readonly squares = new Map<string, Set<RunFace>>();

  /** From (x0, z0) to (x1, z1), open to the right. */
  add(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number): RunFace {
    const long = Math.hypot(x1 - x0, z1 - z0);
    const [ax, az] = [(x1 - x0) / long, (z1 - z0) / long];
    const face = { x: x0, z: z0, ax, az, long, nx: -az, nz: ax, y0, y1 };
    for (const square of squaresOf(face)) this.squares.set(square, (this.squares.get(square) ?? new Set()).add(face));
    return face;
  }

  take(face: RunFace) {
    for (const square of squaresOf(face)) {
      const all = this.squares.get(square);
      all?.delete(face);
      if (!all?.size) this.squares.delete(square);
    }
  }

  near(x: number, z: number, r: number): Set<RunFace> {
    const near = new Set<RunFace>();
    for (const square of squaresIn(x - r, z - r, x + r, z + r)) this.squares.get(square)?.forEach((face) => near.add(face));
    return near;
  }
}

const squaresOf = ({ x, z, ax, az, long }: RunFace) =>
  squaresIn(Math.min(x, x + ax * long), Math.min(z, z + az * long), Math.max(x, x + ax * long), Math.max(z, z + az * long));

function squaresIn(x0: number, z0: number, x1: number, z1: number): string[] {
  const squares: string[] = [];
  const at = (metres: number) => Math.floor(metres / SQUARE);
  for (let i = at(x0); i <= at(x1); i++) for (let j = at(z0); j <= at(z1); j++) squares.push(`${i},${j}`);
  return squares;
}
