import type { FingerPose, ThumbPose } from "@/lib/handMesh";
import type { RigArm } from "./pa";

/** The rig's thumb stands out by this much before it is spread, and spreads this much further for each bit of ours. */
const RIG_THUMB_OUT = 0.5;
const THUMB_AT_REST = 0.35;
const RIG_SPREAD = 1.5;
const FIRST_THUMB_BEND = 0.1;

export type Bends = { fingers: FingerPose[]; thumb: ThumbPose };

/** How the rig's fingers and thumb are bent now, in funwalking's terms. */
export function bendsOf({ fingers, thumb }: RigArm): Bends {
  return {
    fingers: fingers.map((joints) => ({
      curl: joints.map((joint) => -joint.rotation.x) as FingerPose["curl"],
      splay: -joints[0].rotation.y,
    })),
    thumb: {
      spread: THUMB_AT_REST + (thumb[0].rotation.y - RIG_THUMB_OUT) / RIG_SPREAD,
      oppose: -thumb[0].rotation.x,
      curl: [FIRST_THUMB_BEND, -thumb[1].rotation.x, -thumb[2].rotation.x],
    },
  };
}

export function setBends(arm: RigArm, { fingers, thumb }: Bends) {
  fingers.forEach(({ curl, splay }, finger) => {
    curl.forEach((angle, joint) => (arm.fingers[finger][joint].rotation.x = -angle));
    arm.fingers[finger][0].rotation.y = -splay;
  });
  arm.thumb[0].rotation.y = RIG_THUMB_OUT + (thumb.spread - THUMB_AT_REST) * RIG_SPREAD;
  arm.thumb[0].rotation.x = -thumb.oppose;
  arm.thumb[1].rotation.x = -thumb.curl[1];
  arm.thumb[2].rotation.x = -thumb.curl[2];
}
