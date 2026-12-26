# Handoff: nature and small things

Work in progress on top of 4b944b7. Delete this file and `docs/handoff/` before merging.

## The task

The user: "every piece of the world should be built out of some pieces that are sort of fractal, customizable and never show up identically"; "I should never see the same thing twice"; realistic, but allowing alien things; graphics toward AAA and still fast.

**In scope:** plants, animals, people, loose boulders, carried things. **Out of scope** (moved to another agent): cliffs, `crags` in `gen/src/lib.rs`, and how rock blocks are drawn. Nothing was started there. Others own buildings (`kit.rs`, `people.rs`, `sites.rs`, `words.rs`), the page's text, labels and settings, and holds on walls. Keep edits in their files tiny.

Rules: obey "How does it stay smooth?" in `docs/design.md`. Frames no more than about 10% slower. Same seed, same world. No prose anywhere, names only as plain words or generated syllables. Few short comments. No push, merge or pull request. No model names in commits.

## Audit of 4b944b7 (from reading the code; duplicates on screen were not counted)

- Trees: 13 hardcoded kinds, one table row of constants each, 3 kinds to a region. 3 meshes per kind near, 2 at the next distance, 1 beyond, so any fourth tree of a kind was a copy but for turn, width (14%), height (16%) and tint. All leaves came from 16 fixed pictures.
- 1 shrub, 1 herb and 1 rock kind per region, 2 meshes each.
- Animals: 1 grazer and 1 hunter per region. Every animal of a kind used the same 4 meshes, coat and horns; only size differed. About 10 draw calls per animal.
- People: a mesh each from a seed, but one wardrobe for the whole world. Parcel, rolling stone and bird were one fixed shape each. The eight tools had one mesh each for every world.
- Bugs found: a plant's tint was hashed from scene coordinates, so it changed when the origin moved. From level 3 out, plants used a different lattice from nearer levels, so far woods did not match near ones.

## Decisions

- `habit.rs`: every number and choice is asked for by name from a `Habit`, a chain of seeds, each with a sway. Child levels stray only so far. World, region, species, individual.
- Plain numbers in structs made by `numbers!`, so two stocks can be crossed, and strange country is a cross with a `wild` set. No text grammar and no parser.
- Meshes stay few; the vertex shader makes individuals. Each vertex carries the limb it belongs to and where that joins. `own` (random number, age, wind, sheet) swings, stretches, droops or drops whole limbs, leans the plant and tints it. The far picture uses the same lean, tint and breadth.
- Pool of 8 individuals per tree kind; each 192 m square uses 3 of them, so draw calls should stay level. Shrubs and herbs: 3 kinds per region, 2 individuals each.
- Leaves are drawn by the generator, one sheet per species, in a texture array (48 layers of 512, RGB565).
- Herds are instanced, one mesh per body piece per kind; coats are procedural in the fragment shader.

## State

| Piece | Files | State |
| --- | --- | --- |
| Habits | `habit.rs` | done, tested |
| Plants | `flora.rs`, `grow.rs`, `spray.rs`, `site/green.js`, `shape.js`, `land.js` | runs; looks need work; leaf sheets far too slow |
| Boulders, rolling stones | `rocks.rs`, `life.js` | Rust tested; never looked at |
| Animals | `fauna.rs`, `site/herd.js`, `life.js` | Rust tested; page code **never run** |
| People, birds | `creatures.rs`, `game.js`, `land.js` | Rust tested; page code **never run** |
| Tools, parcels | `tools.rs`, `sites.rs`, `game.js` | Rust tested; page code **never run** |

Stand level so far is only age and wind fields in `chunk()`. `docs/design.md` and the README file tables are not updated.

## Measurements

Seed 7. The machine was overloaded (load 13 to 21), so times are noisy: measure the baseline again on the new machine (`git worktree add ../base 4b944b7`, copy `tests/count.py` and `tests/measure_gen.js` in).

Before, `frames.py 7 town country`, two runs (full output in `docs/handoff/frames_before*.json`):

| | frame median | p95 | p99 | dropped | draw calls |
| --- | --- | --- | --- | --- | --- |
| town | 3.9 / 3.7 ms | 9.1 / 7.4 | 13.0 / 11.5 | 2 / 0 of 1500 | 749 / 739 |
| country | 3.9 / 3.4 ms | 11.6 / 8.5 | 16.3 / 12.8 | 25 / 11 of 3000 | 541 / 509 |

Before, `count.py` (eight views averaged):

| | calls | million triangles | geometry MB |
| --- | --- | --- | --- |
| town | 759 | 4.29 | 73.9 |
| country0 | 480 | 4.44 | 68.4 |
| country1 | 714 | 8.24 | 81.6 |
| country2 | 680 | 4.31 | 75.7 |
| country3 | 669 | 5.08 | 75.9 |

Generation in WebAssembly (before: wall time; now: CPU time, 20 samples; so compare loosely):

| | before | now |
| --- | --- | --- |
| tree | 0.04 to 0.08 ms, about 760 triangles | plants 0.33 ms mean; trees under 1700 triangles mean by test |
| stone | 0.10 ms, 360 triangles | 0.51 ms, about 325 |
| leaf sheet, full / far | none | **155 ms (max 381) / 45 ms (max 104)** |
| animal | 0.15 ms, about 2000 triangles | 0.18 ms, about 2140 |
| person | 0.08 ms, about 1060 triangles | 1.81 ms, 3746 at most |
| square, closest | 35 ms | 35 ms |
| wasm | 620 KB | 920 KB |

No frame, draw call, triangle or memory measurement exists for the new code.

## Tests

- `cargo test --release`: 19 passed, 0 failed (one warning: unused `lerp` import in `lib.rs`).
- `smoke.py`: passed after the plant work. With everything in, it timed out at 70 s on the loaded machine, so the present commit is **not known to load**. The slow leaf sheets are the likely cause, but that is a guess.
- Not run on the new code: `names.py`, `puzzles.py 7`, `climb.py 7`, `chains.py`, `frames.py`, `indoors.py`, `saving.py`.

## Commands

```sh
./build.sh
cd gen && cargo test --release -- --nocapture flora fauna rocks tools creatures habit
cd gen && cargo run --release --example leaves -- 7 leaves.ppm 60     # leaf sheets, no browser; last is strangeness
cd tests && python3 looks_nature.py trees 7 '' trees.png              # also: one low rocks beasts far woods
cd tests && python3 looks_nature.py trees 7 x90 strange.png           # laws as in the address
cd tests && python3 count.py                                          # draws, triangles, memory
node tests/measure_gen.js [site directory]                            # generation time and sizes
```

`looks_nature.py` lists `people` and `tools` in its help but has no branch for them yet; `beasts` has never run. Pictures so far, seed 7: `docs/handoff/trees.jpg`, `docs/handoff/leaves.jpg`.

## Next steps, in order

1. Make leaf sheets fast (aim under 10 ms full, 2 ms far). Three orders of stems draw thousands of blades, with several powers and cosines per texel. Draw a few order-1 twigs once and stamp them turned and scaled, or tabulate the blade's outline.
2. Get `smoke.py` passing, then check animals, people and tools in the page. `herd.js`, `somebody`, `giftMesh` and `bag.looks` are new. `bag.looks` is not saved by `worlds.js`; without it a loaded tool gets a new form.
3. Trees: from a distance each spray reads as one giant leaf. Needs gappier, less leaf-shaped sprays, more light and shade within one, smaller and more cards, fuller crowns. Too many kinds in warm regions are 3 to 5 m tall. Colours run too yellow-green and bright.
4. Look at every sheet (`one low rocks beasts far woods`), add `people` and `tools`, across seeds and at x90, and iterate.
5. Run `count.py` and `frames.py`, compare with a fresh baseline, and tune budgets (`within` in `grow.rs`). `sheets` in `green.js` can lend out another kind's layer when all 48 are worn: check how often.
6. Add what is missing: a real stand level for colour and form, parcels that match their words ("a jar of ..."), a test that far and near agree.
7. Section in `docs/design.md`, README tables, `rehearse` covers `M.leaf` and `M.hide`; run every test listed above.

## Still repeating or hardcoded

Stocks and their ranges (`plan` in `flora.rs`, `stock` in `fauna.rs`), blade families, bark kinds (5), coat patterns (7), hats and hair styles, tool archetypes. Trees past 845 m share one mesh and picture per kind. Birds in a flock are copies. The vine stalk is fixed. Carriers (belts, packs) in `sites.rs` are untouched.

## For the merge

- `site/look.js` lost its plant materials, leaf atlas and far-tree album to `site/green.js`; `M.hide` moved to `site/herd.js`. Both are new script tags in `index.html`.
- `site/generator.js` is built: rebuild it, do not merge it.
- `sites.rs`: `gift` moved to `tools.rs`; `B` has a new field `hand`; `gift_on_plinth` ignores its `acc`. A plinth's tool is numbered `site.seed % 99991`, and `lookOf` in `game.js` relies on that.
- `lib.rs`: plants are ten numbers each, not eight; new exports `leaves`, `cobble`, `person`; `gift` and `fauna` take more arguments. `crags` is untouched.
- `Region` has a new field `world`.
- `creature` kinds 9 (person) and 10 (parcel) are gone: use `Gen.ask('person', i, j, seed)` and `giftMesh(8, look)`.
