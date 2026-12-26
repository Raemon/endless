import { lerp } from "@/lib/math";
import { PA, type RigBody, type RigPlayer } from "../climber/pa";

/** How much of what running, and running up or down a hill, adds to each footfall reaches the eye. Funwalking's runs are
 * short; here they last for miles. */
const OF_RUNNING = 0.1;
const OF_HILLS = 0.35;

type Running = RigBody & { runK: number; up_: number; dn_: number };

/** The rig's own feel of effort and footfalls, with a run felt hardly more than a walk. */
export class GentleFeel extends PA.Feel {
  override update(seconds: number, player: RigPlayer, body: RigBody, time: number, calm: number) {
    const running = body as Running;
    const { runK, up_, dn_ } = running;
    const hills = lerp(1, OF_HILLS, runK);
    Object.assign(running, { runK: runK * OF_RUNNING, up_: up_ * hills, dn_: dn_ * hills });
    const felt = super.update(seconds, player, body, time, calm);
    Object.assign(running, { runK, up_, dn_ });
    return felt;
  }
}
