The climber: body, hands and movement. `src/climber/rig/` is copied unchanged from [Raemon/climbing](https://github.com/Raemon/climbing) `src/` at 826e9a8, so a newer copy can go straight over it: `player.js` (how a body moves, holds on and climbs), `hands.js`, `body.js` and `joints.js` (the skeleton, and what its joints will and will not do), `climbers.js`, the heads, `emberKit.js` and `climberPaint.js` (how the climbers look), `feel.js`, `world.js`, `ledge.js` and `core.js`. If Ember's clothes change, so do the numbers of their straps: `STRAPS` in `site/bag.js`.

The files beside it, and `src/lib/`, came from [Raemon/funwalking](https://github.com/Raemon/funwalking) at 0498942 and give the rig types and a camera. `blockClimber.ts` also puts right what clicks do: an empty hand's click always asks for a hold, and one that found nothing is soon forgotten.

`src/endless/` is this game's own: `ground.ts` is the world as the climber meets it (smooth hills, with boxes of rock and masonry standing on them); `climber.ts` is how slopes treat a body, and how the rig, made for rails and level ledges, gets on with stones that lie anyhow; `hands.ts` draws hands square to stones that lie askew; `feel.ts` is how much of a run the eye feels; and `walk.ts` joins them to the page.

`npm ci && npm run build` writes `../site/climber.js`.
