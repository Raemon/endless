# Handoff: rock faces

Delete this file before merging. Task: make cliffs and steep hillsides look like rock rather than stacked bricks, clearly climbable, never repeating, no more than about 10% slower.

**State: half done. The page does not work with this branch if rebuilt: it draws new rock as old cubes and never asks for the holds.** `site/generator.js` is NOT rebuilt, so the committed page still shows the old cliffs. `site/climber.js` comes from the merged commit c1a7fed (click-to-grab fix and `tests/grab.py`), which the coordinator asked for.

## Found: why it looks like bricks
Seen in `tests/rock/before_granite_7.jpg` (only granite was photographed; every other "before" run timed out on the busy machine) and in the old `crags` code:
- Beds all 0.95 m, level, the same in every kind of country; masses on a 2 m grid, 1 to 4 cells long.
- Each mass stands as high as the highest ground under it, so a hill becomes even steps, like a ziggurat.
- Same bevel on every block, so each joint is outlined; the shader gives each block its own texture offset (`Q=P+s*3.`) and its own tint, and darkens its foot (`cr`), which outlines it again.
- Rock starts at a hard line (slope 0.86) and covers everything past it.
- Block colour and texture differ from the ground's steep rock beside it.
- Far squares (`lod` 1) are built to another plan (2.4 m beds, 4 m grid), so faces change as they come near.
- The coordinator measured that 15 of 25 sampled walls had no hold.

## Decided, and why
- **Boxes stay** what is stood on and climbed; only their drawing changes. Drawn faces may only recede from the box, never bulge, and top lips stay within about 3 cm of it, so the edge seen is the edge held.
- **`gen/src/crags.rs`**: 8 m masses split along joints to random sizes, larger on taller faces; `Habit` per kind of rock, bent by world and region; beds from a recursive split shared all along a hill, tilted by `fold`; hard and soft beds by bed number; some opened joints (chimneys) and rare roofs; rock shows by slope, ribs (convexity) and patches of noise, and sinks into the ground where it peters out. Pieces and holds wholly inside a neighbour are left out (`open`; it cannot see over the edge of a square).
- **Holds are a separate question to the generator**, `holds(cx, cz, size, n)` (buffer 4), because on faces 100 to 350 m high they outnumber the pieces 2 to 6 times. Meant to be asked for only when a rocky square is within about 45 m.
- **One plan for near and far**: `Part::Coarse` splits the same masses from the same ids, only stopping sooner. Coarse beds may not line up exactly.
- **Rock should get its own material and shape on the page** (a new `site/rock.js` after `look.js`), used for squares with `b.rock`. This keeps the shared block shader free for whoever rebuilds buildings. A block's `axis` is the look (0 broken, 1 worn, 2 column, 3 hold), and for holds `room` is the look of the rock behind. The angle is always 0. Bits from 2048 up are left alone for the buildings work.

## Hold rules followed (from the climbing agent, by way of the coordinator)
- A hold is the top edge of an unturned box, with 9 cm clear in front and 5 cm above; 3.6 cm proud for half a hand, 9.2 cm for a full one.
- Added holds are `HAND`, never `BODY`: proud `BODY` ledges catch a falling body and make stairs.
- From the ground only edges about 1.3 to 2.3 m above the feet count, within 0.5 m of the look.
- About one per metre both ways on every exposed side, ends included; none below neighbouring ground.
- Mine: 5 to 14 cm proud; thinned to none where `bare` noise is high (blank stretches). The climbing agent's working but brick-like version, against the old code, is `tests/rock/crags_holds.patch`.

## Tools
Build first: `cd gen && cargo build --release --examples`. All take `seed relief cliffs`, with -1 for "as rolled".
- `target/release/examples/cliffs 7 .8 .9`: tallest steep place of each country (form number first), with foot, way up, height.
- `target/release/examples/rock_view 7 .8 .9 1 out.ppm [plain]`: a picture without a browser, about 40 s (it draws five by five squares: draw fewer to be quicker). Its lighting is only a stand-in. The drawn form is in `examples/shape.inc`, meant to be ported to GLSL.
- `target/release/examples/squares 7 .8 .9`: blocks and time per square. `target/release/examples/stat`: pieces and holds per square metre on nine steep squares.
- `cd tests && python3 looks_rock.py out.png 7 .8 .9 6,8 .2,.42 far,foot,hand,side,top`: the real page. `SITE=dir` looks at another build; `W`, `H` set the size. The hand and top views were rewritten after the only finished run and have not been seen working.
- `tests/rock/browser.sh`: the slot lock used on the shared machine. Not needed on a machine of one's own.

Spots used, as `seed relief cliffs form`: `7 .8 .9` with forms 1 granite (1106, -780), 2 (3417, 674), 6 karst (-1122, 2640), 8 volcano (-699, 3509). Also meant: `3 -1 -1` with 5 and 2, `12 -1 .9` with 0 and 9.

## Measured (native, on a busy machine: trust counts, not times)
| | old | now |
| --- | --- | --- |
| 7 .8 .9, near square with rock: mean blocks / most / ms | 4942 / 18843 / 28 | 3844 / 20311 / 31, holds apart |
| the same, far square | 1765 / 5186 / 26 | 2467 / 8111 / 31 |
| 3 -1 -1, near | 2280 / 16781 / 25 | 1692 / 9909 / 31 |
| the same, far | 805 / 3659 / 20 | 746 / 3163 / 21 |

`cargo test --release` was started twice and cut off by the time limit before it reported: the Rust tests have not been run on this code. It does build.

Holds: 0.95 to 1.9 per square metre of steep ground, up to 69000 on the steepest square. Not measured: draw calls, triangles, WASM time, `frames.py`, before or after.

## What the picture says now
`tests/rock/rock_view_granite_7.jpg`: sizes vary and seams are broken, but **it still looks like stacked blocks**, now more like temple ruins. On a slope that faces between two axes, masses step in plan as well as up, and every top is level. Holds look like stuck-on brackets, and some hang over the edges of their piece.

## Next, in order
1. Structure: far fewer, taller masses on steep faces (`deep`, `long`, and the growth with steepness), whole buttresses standing out by one to three metres, less stepping in plan, and beds of granite almost invisible unless they stand out. Judge with `rock_view`.
2. Holds: give them the shape of the rock (flakes whose sides run into the face, seams that run through several pieces). Keep them off corners and off narrow pieces. Aim for no more than one per square metre.
3. `site/rock.js`: port `shape.inc` (fade the fine displacement from 26 m to 14 m; far shape is the same corners), flat normals from derivatives, softer for `WORN`; texture and colour as the steep part of `M.land`, by absolute place and not by block; turf and snow on tops from `glow`. Add it to `index.html` and to `rehearse` in `game.js`; no foot shading or tint for each block.
4. Page: `holds` in `gen.js`; in `land.js` ask for a rocky square's holds within about 45 m and drop them past 60 m; harden them within reach; draw them in the nearest shadow map only. A 32 m square may hold thousands of boxes, so check `settle` and `addBoxes`, and use smaller squares if they are slow.
5. Scree at the foot of faces. Not begun.
6. Tests: a Rust one that steep faces have a connected line of holds from foot to top, and one that pieces vary. Turn the cliff part of `tests/climb.py` into an assertion (today it only prints), on several cliffs in different regions. `grab.py` for the share of walls with holds.
7. Update `docs/design.md` (one list drawn, stood on and climbed; now drawn as broken stone, with holds fetched near) and the README's table, which still says the cliffs are in `lib.rs`.
8. `./build.sh`, then `cargo test --release`, `names.py`, `smoke.py`, `climb.py` on two seeds, `chains.py`, `grab.py`, and `frames.py country` against 4b944b7.

Constraints that still hold: roads, water and town sites clear of rock (`mass` checks `edge`, `level` and `path`); coming down stays hard and falls kill; do not touch `climber/src/climber` or `climber/src/lib`; no prose in the game; few comments.
