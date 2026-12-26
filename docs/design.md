# Why it is built this way

Questions asked while building, and what was decided. If you disagree with an answer, the file named beside it is the place to change it.

**If cliffs must be climbed, does the world become a set of walls?** No. Roads are cut and banked through the hills, no steeper than they must be to join their two ends, so towns can be reached on foot. Forks in canyon country are the exception: a test holds steep spots to under 2% of road. Cliffs are the short way, or the way to something. (`world.rs`, `grade`)

**What makes going down hard, without making it annoying?** Three things that grow with steepness. Loose ground past about 40° carries you with it. Running headlong down a slope ends in a tumble. A cliff has to be climbed down: crouch at the edge, take hold, lower yourself. And a fall of about ten metres kills. You come back at the last place you rested, a camp or a town, without whatever you were carrying for someone. (`climber/src/endless/climber.ts`)

**One system for rock and masonry, or two?** One. Everything solid is a list of blocks, and that same list is drawn, stood on and climbed. A hold is any edge that stands proud, so what looks climbable is climbable, with no second copy to fall out of step. (`kit.rs`)

**The climber only understands boxes that face north, south, east or west. Is that acceptable?** Yes, for anything you hold. Buildings turn by quarter turns, and rock is jointed square, as real sandstone and granite often are. Small loose things may lie at any angle.

**Why does a building exist?** A town is founded where something is worth having: a river, a seam of stone, a harbour, a crossing. Its trade follows from that, its buildings from the trade, and its satellites (farm, mill, quarry, beacon, graves) serve it. Then its years are played out: fire, flood, siege, new rulers, abandonment. Each event changes the buildings, and the people and inscriptions describe those same events. (`people.rs`, `sites.rs`)

**What is allowed to be strange?** Two things, each with rules. Each world has one vanished people, the Makers, with one material and one geometry; their relics and tools are the only "magic". And living things may be unearthly as the world's strangeness rises. There are no jokes standing in fields.

**What should a rolled world change?** Things you notice from the first hill: relief, cliffs, warmth, wet, sea, how many people, how old, how strange. All are in the address, so a world can be shared. (`laws.rs`)

**Do puzzles belong?** Each is a working part of its place: a mill's sluices, a barrow's wheels or inscription, an observatory's mirrors. The last three come from a generator that makes candidates at random and solves them by search. Wheels are scored on how often the right move looks wrong, mirrors on how few settings work, and the best of many is kept. An inscription must have exactly one answer. None blocks a road. (`puzzle.rs`)

**How can no two things be the same, and still belong together?** Nothing alive or carried is picked from a list of models. Each is made by a rule with some tens of numbers, and every number is asked for by name from a habit: the world leans some way, a region bends that, a species bends it again, an individual once more, each by less. So oaks in one valley are alike and yet not copies, and the next valley's are cousins. A few stocks (spruce, palm, deer, ox) say which numbers go together. The stranger the country, the further a species is crossed with numbers no stock allows. (`habit.rs`, `flora.rs`, `fauna.rs`)

**How is a plant a fractal?** A shoot bears shoots, and those bear leaves; the same rule draws the leaves on the sheet and grows the branches they hang from. A limb that ends in a cap, a frond or a lantern is the same limb with another tip. (`grow.rs`, `spray.rs`)

**How can every tree differ when only a few are ever made?** Eight are grown of each kind, and a square of country uses three of them. The graphics card then does the rest: every limb knows where it joins, so for each tree it is swung, stretched, drooped or dropped by that tree's own numbers, and the whole leans with the wind it grew up in and is of its own green. Animals are done the same way, with coats worked out in the shader from cells and waves. (`green.js`, `herd.js`)

**How are leaves drawn quickly enough?** Each kind of plant has its own sheet of leaves and flowers. Only five twigs and three flowers on it are drawn blade by blade; all the others are those, turned, sized, mirrored and shaded, some behind and some in front. That takes about 14 ms in a worker, a tenth of drawing every leaf.

**Why do far trees not turn into blobs, or pop?** A far tree is a photograph of one of the real ones, with the same lean, breadth and colour. Shrinking a photograph of leaves blurs its gaps shut, so when it is small its cover is broken again into flecks that keep still, and the smaller sizes of a leaf sheet are made to cover as much as the largest.

**How can it look rich and stay quick?** A plain wall is one block whose stones are drawn by the shader; only stones that stand out are real. All blocks share one small mesh. Far away the small ones are not drawn and the rest lose their bevels.

**How does it stay smooth?** A frame has sixteen milliseconds, and one late frame is felt more than many slow ones. So the page's own thread only moves things and draws them. When adding to it:

- *Ask the squares, not the generator.* The first question about new country can take the generator tens of milliseconds, because it may have to found a town to answer. Everything a square's corners know (height, water, woods, slope) comes with it when it loads: use `groundH`, `farH`, `waterH` and `spotAt` in `land.js`. For anything else use `Gen.ask`, which goes to a worker, and carry on until it answers. If a new system needs to know something about the ground, add it to what a square brings.
- *Workers send finished goods.* What arrives should be ready to hand to the graphics card and to stand on. Sorting, normals, bounds, boxes: all in `shape.js`, which runs in the workers.
- *One call for many things.* Handing over a thing to draw costs the same for a pebble as for a wood, and again for each shadow map. New kinds of small thing join a grove, a square of blocks, or an album, and are not meshes of their own. Say which shadow maps they belong in (`castsIn`); the widest is redrawn all at once, and shows nothing smaller than a tree. Two instanced meshes never share one shape: give each a `twin`.
- *Compile nothing while someone walks.* A new material goes in `rehearse`, which draws one of everything behind the title page. A material made per thing is a mistake; make one, and tell things apart by their numbers.
- *Do not litter.* What is allocated every frame comes back as a pause every second or so. Search and sort a few times a second, not sixty.

`tests/frames.py` walks through a town, runs across country and travels, and says how long each frame kept the thread and what the worst ones were doing. Run it before and after. (`land.js`, `shape.js`, `climber/src/endless/ground.ts`)
