// The mist one arrives in. It hides whatever has not come yet, so that nobody ever sees a world with pieces missing, and draws back as the country comes in, nearest first.
const Mist = (() => {
  const NEAR = 45; // with this much about them, in metres, somebody can be let in
  const PACE = [8, .7]; // how fast it draws back: metres a second, and more by this share of how far off it is
  const GONE = 6e4; // so far off it can no longer be told from the haze
  const measuring = every(.1);
  let far = Infinity, came = 0, isOpen = false;

  /** How far about there is nothing missing. */
  const reach = () => patchAt ? min(landMissing(), Rocks.missing(), sitesMissing()) : 0;
  const show = () => { if (far > GONE) far = Infinity; U.uVeil.value = min(far, 1e9); };

  return {
    /** Closes in on somebody who has been set down somewhere new. */
    gather(near = NEAR) { far = near; came = 0; isOpen = false; show(); },
    /** Whether there is enough about them to be let in. */
    isEnough: (near = NEAR) => reach() >= near,
    /** Every frame: follows what has come, and never gets ahead of it. */
    lift() {
      if (far === Infinity) return; isOpen = true;
      if (measuring()) came = reach();
      const to = max(NEAR, came); far = to > far ? min(to, far + dt * (PACE[0] + far * PACE[1])) : mix(far, to, eased(2)); show();
    },
    /** Does away with it at once. */
    clear() { far = Infinity; show(); },
    /** Whether it has been there and gone. Plants that change places there are not waited for: that happens all the time, to whoever walks. */
    hasLeft: d => isOpen && d < far,
    get isUp() { return far < Infinity; },
    get far() { return far; },
  };
})();
