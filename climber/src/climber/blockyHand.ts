import { Vector3 } from "three";
import { handRotation, PALM_LENGTH, type HandPose } from "@/lib/handMesh";
import type { V3 } from "@/lib/rig";
import { METRES_PER_BLOCK, toBlockSpot } from "./metres";
import type { RigArm } from "./pa";
import { bendsOf } from "./rigFingers";

/** The blocky hand put where the rig's hand is, bent as its fingers are, with its knuckles on the rig's knuckles, so it
 * holds what the rig's hand holds. */
export function blockyHandOf(arm: RigArm): HandPose {
  const { hand } = arm;
  const toRigKnuckles = -arm.fingers[1][0].position.z;
  const forward = new Vector3(0, 0, -1).applyQuaternion(hand.quaternion);
  const back = new Vector3(0, 1, 0).applyQuaternion(hand.quaternion);
  const wrist = hand.position.clone().addScaledVector(forward, toRigKnuckles - PALM_LENGTH * METRES_PER_BLOCK);
  return {
    wrist: toBlockSpot(wrist),
    rotation: handRotation(inWorld(forward), inWorld(back)),
    ...bendsOf(arm),
  };
}

function inWorld({ x, y, z }: Vector3): V3 {
  return [x, z, y];
}
