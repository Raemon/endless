/** How far round a block a body looks for room, in blocks. */
const REACH = 8;

type Block = [number, number, number];

/** Steps to the blocks within `REACH` of one along each axis: the nearest first, and of those as near, the higher. */
const STEPS: readonly Block[] = (() => {
  const steps: Block[] = [];
  for (let dz = -REACH; dz <= REACH; dz++) {
    for (let dy = -REACH; dy <= REACH; dy++) {
      for (let dx = -REACH; dx <= REACH; dx++) steps.push([dx, dy, dz]);
    }
  }
  const away = ([dx, dy, dz]: Block) => dx * dx + dy * dy + dz * dz;
  return steps.sort((a, b) => away(a) - away(b) || b[2] - a[2]);
})();

/** The block nearest (x, y, z) where `fits` holds, it included: of blocks as near, the higher first. Anything with a
 * body that matter has come into, as it fell or was put, is moved to the nearest place it fits. */
export function nearestWhere([x, y, z]: Block, fits: (x: number, y: number, z: number) => boolean): Block | null {
  for (const [dx, dy, dz] of STEPS) if (fits(x + dx, y + dy, z + dz)) return [x + dx, y + dy, z + dz];
  return null;
}
