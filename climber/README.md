The climber: body, hands and movement, copied from [Raemon/funwalking](https://github.com/Raemon/funwalking) `src/climber` and `src/lib` at 0498942 (whose `rig/` is in turn [Raemon/climbing](https://github.com/Raemon/climbing)). Those folders are kept as they came, so a newer copy can go straight over them; only `threeForRig.ts` differs, because the page already has three.js.

`src/endless/` is this game's own: `ground.ts` is the world as the climber meets it (smooth hills, with boxes of rock and masonry standing on them), `climber.ts` is how slopes treat a body, `feel.ts` is how much of a run the eye feels, and `walk.ts` joins them to the page.

`npm ci && npm run build` writes `../site/climber.js`.
