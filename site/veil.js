// Fog over what has not come yet. Whoever arrives is let in as soon as there is ground to stand on: as far as everything has come they see clearly, and past that is only air.
// As more comes it draws back, until it is gone. `through` and the sky in look.js draw it, in the colour the sky has low down, so that nothing shows against it.
const Veil = (() => {
  const CLOSEST = 26, GONE = 9000, looking = every(.1);
  let isDown = false, far = 0, clear = 0;

  /** How near the nearest thing is that is still missing: ground and its plants, rock, and what people built. */
  const nearestGap = () => max(CLOSEST, min(bareGround, Rocks.gap(), bareSites));

  function draw() {
    U.uVeil.value.set(far * .4, far, isDown ? smooth(GONE, 700, far) : 0);
  }

  return {
    get isDown() { return isDown; },
    get far() { return isDown ? far : Infinity; },
    /** Comes down at once, just short of what is missing. For when nobody can see it: the picture is covered, or there is none yet. */
    fall() { isDown = true; far = clear = min(nearestGap(), GONE); draw(); },
    /** Draws back, never faster than an eye can follow, and never closes in again. */
    lift() {
      if (!isDown) return;
      if (looking()) clear = nearestGap();
      far = max(far, min(clear, far + (far * 1.5 + 15) * dt));
      if (far >= GONE) isDown = false;
      draw();
    },
  };
})();
