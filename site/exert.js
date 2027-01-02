// What a climber's own body is heard to do: hands and feet on rock, and now and then a voice. Rock is heard whenever it is touched. The voice is for what is hard, and keeps quiet for a while after each time, or it would be all one heard.
const voice = { quietUntil: 0, last: -9 }, climb = { at: -9, scuffed: 0, next: .5, spent: 0 };
const tired = () => 1 - limb.stamina, perhaps = share => Snd.chance() < share, roughly = v => v * (.75 + .5 * Snd.chance());

/** Sometimes they are heard to do this: `share` is how often, from 0 to 1. What is `sudden` does not wait its turn. */
function utter(what, share, v, sudden = false) {
  if (dying || limb.mode === 'dead' || time < (sudden ? voice.last + 1 : voice.quietUntil) || !perhaps(share)) return;
  Snd.take(what, roughly(v));
  voice.last = time;
  voice.quietUntil = time + roughly(mix(9, 3.5, tired()));
}

const scuff = (v = .09, side = 0) => Snd.take('foot', roughly(v), side);
const scrape = (v, side = 0, when = 0) => Snd.take('scrape', roughly(v), side, when);
const grit = (v, side = 0) => Snd.take('grit', roughly(v), side, .08 + .15 * Snd.chance());

/** A hand closes on an edge; `fast` is how hard it had to catch them, from 0 to 1: a running jump is next to nothing. */
function takeHold({ hand, speed }) {
  const fast = smooth(5, 12, speed), side = hand * .25;
  if (!Snd.take('grip', roughly(.13 + .2 * fast), side)) Snd.puff(700, .12, .07, 2.5, 0, side);
  if (perhaps(.22 + .5 * fast)) scrape(.05 + .1 * fast, side, .03);
  if (perhaps(.07 + .6 * fast)) grit(.04 + .07 * fast, side);
  if (fast > .5) utter('heave', .8, .2, true); else utter('grunt', .1 + .5 * tired() ** 2, .13);
}

function loseHold({ hand = 0, slab }) {
  if (!scrape(slab ? .1 : .2, hand * .25)) Snd.puff(700, .12, .3, 1);
  grit(.1, hand * .25);
  if (!slab) utter('gasp', .7, .16, true);
}

function pullOver() {
  const wasHanging = time - climb.at < .3;
  Snd.puff(400, .1, .22, 1.5);
  scuff(.1);
  if (!wasHanging) return;
  scrape(.09, 0, .1);
  utter('heave', .25 + .6 * tired(), .17);
}

const HEARD = {
  step: e => footfall(e.speed > 4),
  grab: takeHold,
  release: e => { if (!e.quiet && perhaps(.2)) scrape(.04, e.hand * .25); },
  slip: loseHold,
  lastHand: () => Snd.puff(900, .06, .04, 4), // which will not let go
  exhaust: () => { scrape(.2); grit(.1); utter('gasp', .9, .18, true); },
  mantle: pullOver,
  dyno: () => { scuff(.2); utter('hup', .8, .2, true); },
  wallJump: () => { scuff(.2); utter('hup', .35, .15); },
  kick: () => scuff(.18),
  wallrunStart: () => scuff(.14),
  slideStart: () => Snd.puff(450, .1, .4, .8, 250),
  land: e => { if (e.v <= 5) return; Snd.puff(140, min(.4, e.v * .02), .25); quake = max(quake, e.hard ? .5 : 0); if (e.v > 9) utter('grunt', .8, .2, !!e.hard); },
  splash: () => Snd.puff(500, .4, .7, .5),
  stroke: () => Snd.puff(700, .12, .3, 1),
};

/** Feet that feel for the rock as they climb; breath, when a hold is hard to keep; and getting it back once it is over. */
const breathing = every(1);
function exert() {
  if (limb.mode === 'hang') {
    climb.at = time; climb.spent = tired();
    climb.scuffed += hypot(limb.vel.x, limb.vel.y, limb.vel.z) * dt;
    if (climb.scuffed > climb.next) { climb.scuffed = 0; climb.next = .35 + .6 * Snd.chance(); if (limb.feet !== 'none') scuff(); }
    if (breathing()) utter('breath', .3 * limb.tire, .1);
  } else if (climb.spent && limb.onGround && time - climb.at > .9) {
    if (climb.spent > .5 && tired() > .1) utter('pant', climb.spent, .1, true);
    climb.spent = 0;
  }
}
