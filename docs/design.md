# Why it is built this way

Questions asked while building, and what was decided. If you disagree with an answer, the file named beside it is the place to change it.

**If cliffs must be climbed, does the world become a set of walls?** No. Roads are cut and banked through the hills, no steeper than they must be to join their two ends, so towns can be reached on foot. Forks in canyon country are the exception: a test holds steep spots to under 2% of road. Cliffs are the short way, or the way to something. (`world.rs`, `grade`)

**What makes going down hard, without making it annoying?** Three things that grow with steepness. Loose ground past about 40° carries you with it. Running headlong down a slope ends in a tumble. A cliff has to be climbed down: crouch at the edge, take hold, lower yourself. And a fall of about ten metres kills. You come back at the last place you rested, a camp or a town, without whatever you were carrying for someone. (`climber/src/endless/climber.ts`)

**One system for rock and masonry, or two?** Two ways of making, one way of climbing. What people build is a list of blocks, and that same list is drawn, stood on and climbed. (`kit.rs`) Rock made that way always looked like brickwork, however its blocks were cut, so rock is one function instead: `Rock::bare` says of any point whether it is stone or air. The surface drawn, the boxes a body meets and the edges a hand takes are all read off that function, so they cannot fall out of step. A hold is any edge that stands proud, in either. (`crags.rs`)

**What is in that function?** The hill itself, held back and let go so that it climbs in walls and ledges (beds); blocks that stand out from their neighbours at three sizes, the largest tens of metres across (joints); buttresses, open cracks, thin beds, broken planes, basalt columns, rain flutes. Each kind of country mixes these its own way (`Habit`), bent by the world and by the region. Rock leaves nothing on gentle ground, roads, water or sites (`cover`), and sinks under the soil where it gives out. It is drawn with the ground's own material, so moss, soil and snow run across the join.

**How can every face be climbed, and still have blank ones?** Broad patches are worn nearly smooth. But upright planes run through the hill both ways, a few strides apart, and wherever one comes out at a face there is always a next hold; every face is crossed by some of them. There are more holds where someone could be standing underneath. Tests feel their way up sampled faces from foot to top, and check that feet alone will not do it. When changing the function, keep walls close to upright: a face that leans back puts holds out of reach of whoever stands at its foot.

**Why do the climber's boxes for rock have a kind of their own?** They are a quarter of a metre wide, so they only roughly follow the surface and would seem to crowd the holds set into it. Kind 4 stops a body but is not asked whether a hand has room; the generator has already felt for that on the real surface. (`Rock::boxes`, `climber/src/endless/ground.ts`)

**The climber only understands boxes that face north, south, east or west. Is that acceptable?** Yes, for anything you hold. Buildings turn by quarter turns, and holds on rock face whichever of the four ways is nearest to how their face lies. Small loose things may lie at any angle.

**Why does a building exist?** A town is founded where something is worth having: a river, a seam of stone, a harbour, a crossing. Its trade follows from that, its buildings from the trade, and its satellites (farm, mill, quarry, beacon, graves) serve it. Then its years are played out: fire, flood, siege, new rulers, abandonment. Each event changes the buildings, and nothing but the buildings tells you of it. (`people.rs`, `town.rs`)

**What is allowed to be strange?** Two things, each with rules. Each world has one vanished people, the Makers, with one material and one geometry; their relics and tools are the only "magic". And living things may be unearthly as the world's strangeness rises. There are no jokes standing in fields.

**What should a rolled world change?** Things you notice from the first hill: relief, cliffs, warmth, wet, sea, how many people, how old, how strange. All are in the address, so a world can be shared. (`laws.rs`)

**Do puzzles belong?** Each is a working part of its place: a mill's sluices, a barrow's wheels, an observatory's mirrors. The last two come from a generator that makes candidates at random and solves them by search. Wheels are scored on how often the right move looks wrong, mirrors on how few settings work, and the best of many is kept. None needs a word of explanation, and none blocks a road. (`puzzle.rs`)

**Why does nothing speak?** Writing that explains a world makes it feel smaller. What a player must know is shown: a dot that grows, a mark where a hand would hold, a parcel in the arm, an arrow, a sound that refuses. The one line of text is an inspector, like a debugger's: material, piece, distance, name. It finds what it names by running a ray against what is already loaded, ten times a second, and never asks the generator. (`label.js`)

**Who decides how good it looks?** One object, `Q`, and everything that draws reads it. The pane, the presets and Auto only write to it, through `setTo`, which notes what has to be done about each change; that is done once, before the next frame. To add a setting, add a row to `KNOBS` and read `Q` where it matters. A change that needs only a new number for a shader should be a uniform, so nothing is compiled again. Auto steps down `RUNGS` while frames come slowly, and starts one rung higher next time. Whatever is made again must let go of the old one: `tests/pause.py` counts. (`settings.js`)

**How can it look rich and stay quick?** A plain wall is one block whose stones are drawn by the shader; only stones that stand out are real. All blocks share one small mesh. Far away the small ones are not drawn and the rest lose their bevels. Rock comes in cubes with the same number of cells to a side whatever their size, small ones close by and great ones far off, and leaves out what would be finer than its cells. (`rock.js`)

**How does it stay smooth?** A frame has sixteen milliseconds, and one late frame is felt more than many slow ones. So the page's own thread only moves things and draws them. When adding to it:

- *Ask the squares, not the generator.* The first question about new country can take the generator tens of milliseconds, because it may have to found a town to answer. Everything a square's corners know (height, water, woods, slope) comes with it when it loads: use `groundH`, `farH`, `waterH` and `spotAt` in `land.js`. For anything else use `Gen.ask`, which goes to a worker, and carry on until it answers. If a new system needs to know something about the ground, add it to what a square brings.
- *Workers send finished goods.* What arrives should be ready to hand to the graphics card and to stand on. Sorting, normals, bounds, boxes: all in `shape.js`, which runs in the workers.
- *Hand things over a little at a time.* A rock cube is sent to the graphics card on its own, one to a frame, before it is shown, and its boxes go into the climber's world a few hundred at once.
- *One call for many things.* Handing over a thing to draw costs the same for a pebble as for a wood, and again for each shadow map. New kinds of small thing join a grove, a square of blocks, or an album, and are not meshes of their own. Say which shadow maps they belong in (`castsIn`); the widest is redrawn all at once, and shows nothing smaller than a tree. Two instanced meshes never share one shape: give each a `twin`.
- *Compile nothing while someone walks.* A new material goes in `rehearse`, which draws one of everything behind the title page. A material made per thing is a mistake; make one, and tell things apart by their numbers.
- *Do not litter.* What is allocated every frame comes back as a pause every second or so. Search and sort a few times a second, not sixty.

`tests/frames.py` walks through a town, runs across country and travels, and says how long each frame kept the thread and what the worst ones were doing. Run it before and after. (`land.js`, `shape.js`, `climber/src/endless/ground.ts`)

## How everything people build is made

**Why a grammar?** So that a town, a house, a window and the moulding over it are all made the same way, and can all be changed in the same place: `gen/src/world.grammar`. A rule is given a box of space, cuts it up, and hands the parts to other rules, until a part is one block. The file explains its own language at the top. A slip in it is reported with its line and what was probably meant, and `cargo test` checks it.

```
window_row: up { sill -, window_high across { ~ -, window_wide clear window, ~ - }, ~ - }
pitch by town = 0.5..1.25 | 1* ?cold 1.0..1.5
```

**How can a people have a style, without a list of styles?** By habit. Every choice in the file has weights and every number has a range. The world bends all of them a little, from its seed. Each of its four peoples bends them again, hard; then the town, then the building. So a people has its own way with every rule, down to rules nobody has written yet. What is left over is settled piece by piece, which is why no two things are the same. `by people`, `by town` or `by building` after a rule's name settles it once for the whole of that: use it for what should match, such as a town's windows. How hard each level bends is in the four `level` lines.

**How do I change…**

| to change | edit |
| --- | --- |
| how different peoples are from each other, or houses in one town | the `level` lines |
| street plans | `town` and `quarter`. `street`, `lane`, `square`, `plot`, `green` and `quay` are the pieces |
| what kinds of house there are | `house_plan`. `body` is a part under one roof, `open_body` a porch, `yard` and `court` are open; tags such as `+wing` tell later rules what it is |
| rooms, storeys | `inside`, `floors`, `storey` |
| roofs | `main_roof`. A roof is a curve: each `leg` has a slope and a share of the way to the middle; `lift` breaks it to start again higher; `hip` is 0 for gables, 1 for none |
| fronts | `opening` for what a bay can hold, `dress` for what runs the whole height, `head`, `surround`, `bars` for windows |
| a people's emblem | `motif`, which is one square cut again and again in the same way |
| what is in a room | `furnish`, then the room's own rule. `by_wall 1.2 1.9 0.35 shelf` finds a place for a shelf that size |
| what things are made of | `walling`, `covering`, and the colour ranges after them |

To add a kind of building, add a way to `house_plan`, and draw it with `cargo run --release --example look -- a.ppm Town 1,2,3 1`. To add a word that draws something new, add it to `VOCABULARY` and `Maker::word_` in `grow.rs`.

**What is not in the grammar?** What has to be worked out rather than chosen. Which walls two rooms share, where a door can go, stairs that fit and leave headroom, and a place for a table that blocks nobody (`plan.rs`, `room.rs`): each is tried and checked, and thought out again if it shuts anything in. And what the years did: fire, siege stones, bricked-up doors (`town.rs`, `house.rs`).

**How is a wall climbable?** About one stone to each square metre stands out far enough to hold, spread evenly. Those stones, and all that dresses a front, are for hands only, and never catch somebody falling. (`Kit::wall`)

**How does the page know what a thing is?** Each block carries the number of its name, and the place's JSON lists the names as `pieces`: the rules that led to it, as `house/wing/roof/ridge`.
