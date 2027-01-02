# Why it is built this way

Questions asked while building, and what was decided. If you disagree with an answer, the file named beside it is the place to change it.

**If cliffs must be climbed, does the world become a set of walls?** No. Roads are cut and banked through the hills, no steeper than they must be to join their two ends, so towns can be reached on foot. Forks in canyon country are the exception: a test holds steep spots to under 2% of road. Cliffs are the short way, or the way to something. (`world.rs`, `grade`)

**What makes going down hard, without making it annoying?** Three things that grow with steepness. Loose ground past about 40° carries you with it. Running headlong down a slope ends in a tumble. A cliff has to be climbed down: crouch at the edge, take hold, lower yourself. And a fall of about ten metres kills. You come back at the last place you rested, a camp or a town, without whatever you were carrying for someone. (`climber/src/endless/climber.ts`)

**One system for rock and masonry, or two?** Two ways of making, one way of climbing. What people build is a list of blocks, and that same list is drawn, stood on and climbed. (`kit.rs`) Rock was that once and looked like brickwork; then it was one smooth surface, and nobody could tell what was a hold. Now it is stones again, but rough ones: solids with flat faces, all a little askew, of every size, with corners knocked off. What is drawn, the boxes a body meets and the edges a hand takes are all read off one list of them, so they cannot fall out of step. (`crags.rs`)

**How does a hill become stones?** Beds that tilt and fold are cut by joints both ways into great blocks. Those are split again across their longest side, more in some stretches than others, and wherever the rock gives out. A block's faces that look down the hill stand where the hill is, give or take, and the hill itself is held back and let go so that it climbs in walls and ledges; buttresses stand further out. Each kind of country mixes these its own way (`Bedding`), bent by the world and by the region. Every steep face is then split in two, each half again, and so on by chance (`split`): mostly down to stones as small as a hand, which are built close by (`rubble`), but some are left as slabs with nothing to hold. How `sheer` a face is goes by stretches, a few strides across or a whole cliff, so that one has to look for a way up; a test sees to it that most cliffs have one. Where the rock is `massive` the blocks are not split either and lie flush, and here and there the whole wall of a bed is one slab (`slabs`), too tall to reach over and long enough to run along. Rock leaves nothing on gentle ground, roads, water or sites (`cover`). Toward where it gives out it stands no further out than the hill, and past the brow of a hill (`crest`) nothing stands above the ground: stones that did looked like a wall somebody had left there, and one could see into them from behind. Soil and grass come up over whatever is level with the ground (`lies` in `M.rock`).

**How can every face be climbed?** By how unevenly it is built. Where a stone stands out from the one above it there is an edge, and with stones no higher than an arm is long there is always a next one. Tests feel their way up sampled faces from foot to top, and check that feet alone will not do it, and that the hill does not come out between the stones. Keep walls close to upright: a face that leans back puts holds out of reach of whoever stands at its foot.

**Why did climbing feel unreliable, and what holds it up now?** The rig is the climbing game's, made for rails and rows of pockets on upright walls. On stones that lie anyhow, half of what looked like a hold was none, most looks up a wall offered nothing, and a body would not go over a ledge that leaned. So every edge round the top of every stone is felt all along for room, just where it is drawn (`tops`, `body`), and is told in shorter pieces where it lies askew; `drawn_edges_can_be_held` looks for edges that fingers fit over and have no hold; and `climber/src/endless/climber.ts` lets a hand reach further the higher one has pulled up, and feet stand on uneven tops and on the hill. A hand goes to the very spot looked at, anywhere along an edge (`climber/src/endless/aim.ts`), or a little way along to the nearest it can have; if it can have none of the edge that is looked at, it gets none, rather than some other, and the edge is marked half as clearly (`climber/src/endless/sight.ts`). A body leans as far as the hand that holds lets it. What is marked clearly is always what a click takes, and the mark is a thin line folded over the edge as it is drawn, tilted and bent with it, which is not quite where the climber reckons the hold to be (`climber/src/endless/edge.ts`). A hand is never sent where drawn rock or a wall hides the hold from where one looks (`isHidden`), except over a lip one lets oneself down by. Measure changes by letting a simulated person climb, not by clicking on marks: those always worked.

**How does a hand fit what it holds?** The climber holds every edge as if it were level and square. What is drawn leans, slopes and breaks off, so the edge is felt for again with short rays on the drawn rock: where it runs, how its top and its face slope, and what room is over and under it. The hand is put there, tilted with the edge, on its knuckles or its fingertips by how deep the top is, and each finger closes until it lies on the rock under it. What can be held and reached is reckoned as before, by the hold's own box; but an arm that is drawn strained past what a shoulder does still loses its hold. (`climber/src/endless/grip.ts`, `tests/grips.py`)

**What do clicks do?** A click with an empty hand takes hold, a click with one that holds lets go, and neither ever does anything to the other hand. The last hand holding on is let go only with Ctrl, which lets go of both. A hand that finds nothing gropes for it, and then waits just over the bottom edge of the view until it or the body is needed; it takes nothing until it is sent again. (`tests/hands.py`, `tests/groping.py`)

**What if two stones are nearly flush?** Then it looked as if fingers would fit, and they did not. So a stone now stands out by a few centimetres or not at all, and what thin edges are left can be held, by the tips (`crimp`, marked redder): for a few seconds. They are for getting past, not for resting on. (`TIPS` in `crags.rs`, `CRIMP_COST` in `climber/src/endless/climber.ts`)

**How does one run along rock that faces anyhow?** The rig knows only walls that face along x or z. So the generator lists every bare upright face with the boxes (`runs`), and a run follows those, from one to the next where they nearly line up. Lumps on the face are passed over, or every one would end it. (`climber/src/endless/wallrun.ts`)

**How can a hold be seen without its marker?** It is the top of a stone, and tops are always lighter than sides, whatever the light: a low sun would have it the other way about, so the page works out what a top would get and holds the sides under that. Every corner carries how far it is from four edges of its face, so the page knows how near any spot is to an edge, however far apart the corners are, and wears the margin of each stone pale and rough with textures, not triangles. (`Skin`, `M.rock`)

**Why does rock never pop?** The same stones are drawn at every distance, so coming closer changes nothing about them. At the far edge of where rock is drawn they are sunk in the hill, and come up out of it over seventy metres of walking. What a face will be built of is painted on it at any distance: the page splits it by the same rule and the same numbers for each dot it draws (`piece` in `M.rock`; keep it in step with `split`), so the cracks one sees from afar are those between the stones one comes to hold. The small stones of the faces lie sunk in the great ones until one is near, and grow out over twenty, well inside the cubes that have them. The narrowest cubes have only those small stones, and are drawn over the wider ones as each comes. Only the widest cubes, over a hundred metres off, split their blocks less; where narrower ones take their place the two dissolve into each other, all at once if they have all come, and close to a face part by part, for what can be held must be seen. (`ROCKV` in `look.js`, `seem` in `rock.js`)

**How does a mountain come to look like one?** By being worn. A trail with sections across it was tried, with blank rock on either side, and it looked and played like an obstacle course wound round a drum. Now land is pushed up while rivers cut into it, age after age, on a grid (`Relief::worn`), and ridges, spurs and corries are where the water left them. It takes a quarter of a second, once, in each worker.

**What makes some of a hillside wall and some of it slope?** Its beds (`weathered`). Every bed is a slope that can be walked and then a wall, and the steeper the hill, the more of the bed is wall, so there is hardly any ground that is neither. In some stretches a few hard beds make long cliffs; in others the hill is broken into crags one scrambles over or walks between; elsewhere it is a plain slope. The endless country's hills are made by the same rule. `cargo run --example steep` says how much there is of each: about two thirds of a mountain can be walked.

**Then what makes anybody climb?** On a mountain to climb one bed in two is great: a cliff right round it, whatever the slope. Nothing else is forced, and one may go up anywhere. `cargo run --example ways_up` finds the way that asks for least climbing. A wall's steepness must be worked out from how fast one really goes from bed to bed: worked out from the hill at large, bumps stretched walls into ramps, and every mountain could be walked up.

**How can there be caves, when the ground is a height for each spot?** A cave is made of hollows, and a hollow is a stone turned inside out: flat faces along the joints, and nothing within. One sum, a flat piece less what lies in the hollows (`less`), cuts the ground's triangles, the faces of great stones, and the walls of one hollow where another meets it. The small stones that stand out of a wall are never cut: hands hold them there, in the hollow. A hollow's walls are rock like any other, with holds, and with smooth ones to run along. For feet and hands the rock was already told in upright runs, so a hollow takes a piece out of each; about a cave the ground is told so too (`PIERCED`), and the page no longer takes it for solid all the way down. Clefts are the same with no roof. What water made is a string of many-sided hollows; what people cut is square, of courses, and so are the ruins that stand outside.

**Can one be trapped?** A fall kills, or can be climbed out of: no pit is as deep as a deadly fall, and whatever has to be climbed has a line of good holds up it. `nobody_is_left_in_a_cave` tries every place in some dozens of caves and clefts, on the very boxes the climber gets, for a way out. A cave that a body does not fit through all along is dug again (`has_room_along`).

**What spoils a climbing game, and what was done about it?** *Losing much for one slip*: whoever dies comes back to the last open ground they stood on. No mark says so. *Not knowing where to go*: from the shore one sees the summit and its fire, and what can be walked is green. *One wall after another*: there are slopes, woods and meadows between, and what grows changes on the way up (`ZONES`). *Being told*: nothing says which keys to press.

**What keeps all this from being felt?** The page never makes any of it: workers do, and the nearest comes first. A body underground is held still for as long as the floor under it has not come (`Rocks.isFirm`), and set down where they last rested if it never does. `python3 tests/frames.py 7 mountain cave --laws .u1` measures a run up a mountain and a dash through a cave.

**What lies at the foot of a face?** Loose stones, many small and few large, thickest under the steepest ground; they are planted like any other stone, so only those over half a metre turn a walker aside, and being round they always let them past. What lies loose on ledges is part of the rock. (`scree`, `litter`)

**Why do the climber's boxes for rock have a kind of their own?** They are a quarter of a metre wide, so they only roughly follow the stones and would seem to crowd the holds set into it. Kind 4 stops a body but is not asked whether a hand has room; the generator has already felt for that on the real surface. (`Rock::boxes`, `climber/src/endless/ground.ts`)

**The climber only understands boxes that face north, south, east or west. Is that acceptable?** Yes, for anything you hold. Most of a building turns by quarter turns. What does not, a drum or the slats of a roof, has boxes that are only roughly where it is, those of a slat going up in low steps so that one stands about on what is drawn, and its edges are told apart, where they are drawn (`edges` in `shape.js`); and holds on rock face whichever of the four ways is nearest to how their face lies. Small loose things may lie at any angle.

**Why does a building exist?** A town is founded where something is worth having: a river, a seam of stone, a harbour, a crossing. Its trade follows from that, its buildings from the trade, and its satellites (farm, mill, quarry, beacon, graves) serve it. Then its years are played out: fire, flood, siege, new rulers, abandonment. Each event changes the buildings, and nothing but the buildings tells you of it. (`people.rs`, `town.rs`)

**What is allowed to be strange?** Two things, each with rules. Each world has one vanished people, the Makers, with one material and one geometry; their relics and tools are the only "magic". And living things may be unearthly as the world's strangeness rises. There are no jokes standing in fields.

**How long may one walk without coming to anything?** About half a minute. Places stand two hundred metres apart, so between them, twice on every leg of road and at three spots in the open for every cell, there is something small: a seat, a spring, a bit of wall, a door with no house. None of it is a wonder. It is made by the people of that country in their own stone, so it belongs where it stands, and what is truly strange stays rare. (`ways.rs`, "between places" in `world.grammar`; `cargo run --release --example stops` measures it)

**How does one know one is getting somewhere?** Every road leads to its town, and by it stand waymarks with a course for each leg still to go: five, four, three. What is by the road changes from old stones to benches and carts as the town comes nearer, and just before a town, or anything great, the road runs between a pair of its own posts or stones. (`legs`, `between`)

**What should a rolled world change?** Things you notice from the first hill: relief, cliffs, warmth, wet, sea, how many people, how old, how strange. All are in the address, so a world can be shared. (`laws.rs`)

**Do puzzles belong?** Each shuts a door that somebody had a reason to shut, or a stone laid over something. None needs a word of explanation, and none blocks a road or anything one must have. See "How the world keeps its secrets", below. (`puzzle.rs`, `tricks.rs`)

**Why does nothing speak?** Writing that explains a world makes it feel smaller. What a player must know is shown: a dot that grows, a mark where a hand would hold, a parcel in the arm, an arrow, a sound that refuses. The one line of text is an inspector, like a debugger's: material, piece, distance, name. It finds what it names by running a ray against what is already loaded, ten times a second, and never asks the generator. (`label.js`)

**Who decides how good it looks?** One object, `Q`, and everything that draws reads it. The pane, the presets and Auto only write to it, through `setTo`, which notes what has to be done about each change; that is done once, before the next frame. To add a setting, add a row to `KNOBS` and read `Q` where it matters. A change that needs only a new number for a shader should be a uniform, so nothing is compiled again. Auto steps down `RUNGS` while frames come slowly, and starts one rung higher next time. Whatever is made again must let go of the old one: `tests/pause.py` counts. (`settings.js`)

**How can no two things be the same, and still belong together?** Nothing alive or carried is picked from a list of models. Each is made by a rule with some tens of numbers, and every number is asked for by name from a habit: the world leans some way, a region bends that, a species bends it again, an individual once more, each by less. So oaks in one valley are alike and yet not copies, and the next valley's are cousins. A few stocks (spruce, palm, deer, ox) say which numbers go together. The stranger the country, the further a species is crossed with numbers no stock allows. (`habit.rs`, `flora.rs`, `fauna.rs`) What people build bends in the same way, but there it is the rules of the grammar that bend, and that is called a `Custom`. (`grammar.rs`)

**How is a plant a fractal?** A shoot bears shoots, and those bear leaves; the same rule draws the leaves on the sheet and grows the branches they hang from. A limb that ends in a cap, a frond or a lantern is the same limb with another tip. (`shoot.rs`, `spray.rs`)

**How can every tree differ when only a few are ever made?** Eight are grown of each kind, and a square of country uses three of them. The graphics card then does the rest: every limb knows where it joins, so for each tree it is swung, stretched, drooped or dropped by that tree's own numbers, and the whole leans with the wind it grew up in and is of its own green. Animals are done the same way, with coats worked out in the shader from cells and waves. (`green.js`, `herd.js`)

**How are leaves drawn quickly enough?** Each kind of plant has its own sheet of leaves and flowers. Only a few twigs and flowers on it are drawn blade by blade; all the others are those, turned, sized, mirrored and shaded, some behind and some in front. That takes about 8 ms in a worker.

**Why does a crown not look like cards?** A picture of a branch, on a card, reads as one huge leaf. So a tree's pictures are loose clouds of small leaves with no outline of their own, about a third leaf and the rest gaps, and a crown is clumps of many such cards, crossing each other round the ends of its shoots (`puff`), with strings hanging from them for a willow (`curtain`) or lying along the limb for a fir (`sweep`). A crown too wide for its cards to cover gets larger ones (`FULL` in `shoot.rs`). (`cloud`, `loose` in `spray.rs`)

**What gives a wood its rhythm?** Thickets and glades, each kind mostly in groves of its own, saplings beside old trees, and here and there one that died standing. (`chunk` in `lib.rs`, `DEAD` in `flora.rs`, `oneOf` in `shape.js`)

**What does the setting for trees do?** It says how far off trees are real, and how much of each is made: under a third of its leaves at the lowest, all at the highest. Leaves are left out evenly and the rest are drawn larger, so a tree keeps its shape and its crown stays full, and the picture that stands for it far off need not be taken again. At Low and Medium the country has no more triangles than when every tree was one of a few models. (`leafShare` in `green.js`, `regrow` in `land.js`)

**Why do far trees not turn into blobs, or pop?** A far tree is a photograph of one of the real ones, with the same lean, breadth and colour. Shrinking a photograph of leaves blurs its gaps shut, so when it is small its cover is broken again into flecks that keep still, and the smaller sizes of a leaf sheet are made to cover as much as the largest.

**How can it look rich and stay quick?** A plain wall is one block whose stones are drawn by the shader; only stones that stand out are real. All blocks share one small mesh. Far away the small ones are not drawn and the rest lose their bevels. Rock comes in cubes, small ones close by and great ones far off; faces against another stone or looking into the hill are never made. (`rock.js`)

**How does it stay smooth?** A frame has sixteen milliseconds, and one late frame is felt more than many slow ones. So the page's own thread only moves things and draws them. When adding to it:

- *Ask the squares, not the generator.* `Gen.now` answers at once, on the page's thread. The first question about new country can take the generator tens of milliseconds, because it may have to found a town to answer. Everything a square's corners know (height, water, woods, slope) comes with it when it loads: use `groundH`, `farH`, `waterH` and `spotAt` in `land.js`. For anything else use `Gen.ask`, which goes to a worker, and carry on until it answers. If a new system needs to know something about the ground, add it to what a square brings.
- *Workers send finished goods.* What arrives should be ready to hand to the graphics card and to stand on. Sorting, normals, bounds, boxes: all in `shape.js`, which runs in the workers.
- *Hand things over a little at a time.* A rock cube is sent to the graphics card on its own, one to a frame, before it is shown, and its boxes go into the climber's world a few hundred at once, or all together if somebody is already at it. On arriving, what is close comes finest first and the distance comes coarse, and the walker is let in once all rock within eleven metres can be stood on. Should rock still arrive where someone already is, they are lifted on top of it.
- *One call for many things.* Handing over a thing to draw costs the same for a pebble as for a wood, and again for each shadow map. New kinds of small thing join a grove, a square of blocks, or an album, and are not meshes of their own. Say which shadow maps they belong in (`castsIn`); the widest is redrawn all at once, and shows nothing smaller than a tree. Two instanced meshes never share one shape: give each a `twin`.
- *Compile nothing while someone walks.* A new material goes in `cast`, one of everything, which is drawn before anyone is let in. A material made per thing is a mistake; make one, and tell things apart by their numbers.
- *Let nothing grow with the walk.* Whatever is kept because somebody passed it has a most, or goes when it is far off: `keep` in `stage.js` does it for shapes, `survey` for squares, `siteStream` for places. What somebody has done is the only thing that may grow, because it is saved.
- *Do not throw away what is still coming.* A place or a square that has been asked for is kept until it arrives, however far off, or a slow machine asks for it again and again and never has it.
- *Look at what is near, not at everything.* What happens in each frame goes over a few tens of things. Over hundreds, sort out the near ones now and then, as `gatherTrunks` does.
- *Do not litter.* What is allocated every frame comes back as a pause every second or so. Search and sort a few times a second, not sixty: `every` says when.

`tests/frames.py` walks through a town, runs across country and travels, and says how long each frame kept the thread and what the worst ones were doing. Run it before and after. (`land.js`, `shape.js`, `climber/src/endless/ground.ts`)

**How much memory does it take?** In a steep world at Auto, the page's process holds about 530 MB on a phone and 630 on a desktop, of which each worker's generator has 30 to 75, and the graphics card another 420 and 640. The largest single thing is the album of far trees, 157 MB at every setting. No test holds it to that: one that did took minutes.

**How do several people walk in one world?** The generator already gives everybody the same country from the same address, so only what people do to it is sent. The address is the room. The server keeps some keys, some numbers and the time, and passes on the rest unread; it knows no rules of the game. (`server/rooms.js`, `company.js`)

**What if the server forgets?** It keeps everything in memory, and a free one sleeps. But each walker's save has the keys of all they have heard of, and on meeting they tell those the server did not name. That is why what is opened can never be shut again, and why the state of a puzzle is sent whole and not turn by turn. If two turn it at once, the last to reach the server is right for both.

**How does one see somebody else climb?** Their page sends where the joints of their body are, nine times a second to whoever is near, and a copy of the climber's body is put so, 220 ms late. Working the body out again from what they pressed would need their holds, their springs and their random numbers. The server sends those far away or paused only where somebody is, and seldom, for all it sends is counted by Render. A head is over two thirds of the body's triangles, so from eighteen metres it is a plain one. (`postures.js`, `friends.js`)

**Who moves the animals?** Whoever came upon a herd minds it, and tells the others four times a second where it is and what it is about; the others' copies walk there on their own legs. Everyone awake can startle it. When its keeper leaves or pauses, whoever near by has been awake longest takes over. An animal's looks come from the herd's number. Horrors are minded in the same way, but told of eight times a second and at once when they change their mind, and each page says only of its own walker whether they are caught: that is fair to whoever is late on the line. (`minding.js`, `herds.js`, `hordes.js`)

## Where things go

What the code has settled on, so that the next thing is done as the last was.

**Which file?** One to a subject; the README lists them. In the page all files share one scope and load in the order `index.html` gives, so a file may use another's functions, but may use its values while loading only if that one came first. `tests/names.py` finds names that are missing or taken.

**How does something come and go?** `put` places a thing in the world. `drop` takes it away for good, and lets go of its shapes on the graphics card. A shape that several use comes from `keep`, which remembers the last few and marks them as shared, so that `drop` leaves them be. A shape that borrows another's numbers is a `twin`, and lets go only of its own; the rest leaves the card when nobody remembers the shape it came from. What is only here for a while goes in with `tempAdd`. Whoever puts things on the stage also says, with `onLeaving`, how they are cleared when somebody goes somewhere else entirely; `travel` knows nothing of them. (`stage.js`, `look.js`)

**What is heard when nothing happens?** Mostly nothing. There used to be a bed of filtered noise for the wind, another near any water, and a drone under it all; however quiet, that sounds like a fault in the speakers. So whatever is heard has a cause and an end: a gust, a wave, a bird, a drip, and now and then a chord that comes up and goes again. What must go on, rain and streams, is made of many single drops and bubbles over a low rumble. `listen` in `life.js` says what a spot is like, ten times a second, and `ambience` in `sound.js` decides what that sounds like. What happens somewhere is heard from that side (`sideOf`). Where the haunted wood is thick nothing sings. `tests/sound.py` measures that calm places do fall silent, and writes what it heard to files if given a directory.

**Why is climbing recorded, when all else is made live?** A made-up grunt sounds like a machine, and so does a made-up hand on stone. `climbing.mp3` holds some fifty short takes of ten kinds, made with ElevenLabs, cut and levelled; `TAKES` in `sound.js` says where each is. No take comes twice running, nor before the others of its kind, each time a little other in pitch and colour. Rock is heard at every touch. The voice waits three to nine seconds after each time, and is likelier the more tired they are; only what is sudden, a slip, a leap, a hard catch or a hard landing, and getting one's breath back at the end, may come sooner. Without the file there are knocks and no voice. (`exert.js`)

**What time is it?** `time`, in seconds, which stands still during a pause. `every` is for what happens now and then, `later` and `until` for what happens after a while. Only what is about the page itself, or comes over the line, goes by the browser's clock, for that carries on during a pause: loading, the mouse, the pane, fading the sound.

**What happens when somebody starts a world?** They are let in as soon as 45 metres about them are complete, and the rest comes in behind a mist. The mist is not for show: every tenth of a second it asks the squares, the rock and the places how far off the nearest thing is that is missing, and never draws back past that. So whoever adds something that streams in must say what of it is missing, in `reach` in `mist.js`. Mist has one colour in any one direction, whatever is behind it, and lies in the sky as high as hills do, so what has not come cannot be told from what is hidden. `travel` and waking after a fall go the same way. The tests wait for all of it and then `Mist.clear()`. (`mist.js`, `arrive` in `game.js`)

**In what order does it come?** As it would be seen: nearest first. What is asked of the generator waits in one line on the page, not in the workers, so that something close by can still go ahead of a mountain on the horizon; say how far off it is with `Gen.from(metres).ask(…)`. Coarse squares, which only stand in for fine ones, come last while there is mist, and first once somebody is walking.

**How can a world be there as soon as the page is?** It is not, but it seems so. The title page shows a picture of just what one would see on starting: one that the page took when they last paused, or one that ships with it (`tests/portraits.py`). Behind it the workers make what is within a hundred metres of there, for the world on offer first and then for each kind, and the browser's store keeps it. The picture stays up until the place itself can take over, which is mostly the time the graphics card needs. The land is not shipped, for it would be ten megabytes for each place, and is made sooner than that is sent. All this only ever answers a question before it is asked (`Gen.stock`): what is missing or out of date is made as always. The store is named by a hash of the generator, so a new one starts it afresh. (`ahead.js`)

**Which world is offered?** The one they last went to, or whichever is shown if they have been nowhere. Picking another kind gives the last one if it was of that kind, or the one that is shown; but a world somebody has rolled, or set the laws of, keeps its number and only changes its kind. (`ofKind` in `worlds.js`)

**Why is the page opened again for another world?** One page holds one world: too much of it is set once, down to what is in the shaders. Nothing is made before a world is picked, so that is only so for somebody who has been in one already, and the new page goes straight there. (`goTo` in `worlds.js`)

**How is the generator asked?** `Gen.ask` goes to a worker. If the answer matters only where somebody is now, wrap it: `await here(Gen.ask(…))` never comes back if they have left since, so nobody has to check. `Gen.now` answers at once and may take long; see above.

**Who says what a number means?** The generator. Sizes, names, kinds, and the order of numbers in a record that both sides use are in `shared.rs` or named there; build.sh writes them into `generator.js` as `SHARED`. Read a record by name, as `a[i + BLOCK.turn]`.

**How does something become usable?** The generator, or something left lying, offers a `hot`: an action, a spot and a reach. A row in `ACT` says what E would do to it, what it is called, and does it. Looking, the label and the hand all read that row. A puzzle is a row in `WORK`. (`use.js`, `puzzles.js`)

**What do materials share?** `matter` puts our own light, air and noise into every one. What two shaders both need (`frosted`, `facing`, `painted`, `depthOnly`) is written once, in `look.js` or `green.js`.

**How is something shared?** Say it with `tell` and hear it with `onWord`; both do nothing alone. Open or take something only through `openForAll`. Ask `walkers()` who is in the way or might be startled, not `me`. A new puzzle needs a `follow` and a `most` in its row of `WORK`. Check whatever is heard before using it, since a stranger may have said it. (`company.js`)

**What is saved?** Where somebody is and where they last rested, what they carry and wear, their errand, the time of day, and the keys of what they have opened or taken. Settings are kept apart, in `settings.js`. All else comes from the seed, so a key must be made from the place and never from the order things were loaded in. (`save` in `worlds.js`)

## How the haunted wood works

A haunted world is the same world with a mode set in its address (`.n1`), so any seed can be one. Without it `wood` is null, no shader is changed and the generator makes just what it always did.

**How is there always a coast?** `haunt::find` looks out from the middle of the world for a shore with open water on one side and room for a wood on the other. Some worlds have no sea to find, so a haunted one never has it lower than usual, and always has some coastal country. A test tries two hundred worlds, a fifth of them as hot and dry as can be. (`haunt.rs`)

**What says where the wood is?** One number, the metres in from its edge, worked out from its heart, the seed and the day and nothing else, so that everybody in a world has the same wood. Rust, JavaScript and the shaders each have the sum, with the numbers in it from one list (`wood` in `shared.rs`), and `tests/horror.py` compares all three.

**How does it creep?** The page's sum is smooth; the generator is told of it in steps of six metres, and the squares the edge has crossed are planted again. New trees come up small and grow with each step. Those that stood there before stay what they were. Nothing old is taken away until all of the new is ready, and however fast time goes the next step waits for the last. (`creep.js`)

**What is dark?** `darkAt`: night, or deep under crowns, whichever is more, less what lamps and fires give. Crowns are only where trees can stand, so steep rock, water and the ground about buildings are light by day; the generator makes a map of that for the page and the shaders. Clearings are light too, but only by day. Night and crowns go by place and time alone; lamps go by which places are loaded. Horrors come only where it is darker than `DARK` and go nowhere lighter than `LIGHT`. One that is caught by the day makes for the nearest dark, and is taken away once nobody is looking.

**Why can they be seen at all?** The air under the trees is a pale damp, by night as well, that trunks and bodies stand dark against; and a horror has a faint edge of light of its own, and eyes that shine. Whatever else shone in the wood is put out, so that nothing outshines them. (`rot.js`, `M.fiend` in `writhe.js`)

**What gets worse?** Two things, each by depth and by days: how rotten the ground is, and `menaceAt`, which says how many horrors come, how soon, how great, and how long they wait before they run.

**How does the deep wood look dense at little cost?** By a second, closer lattice of trees, nearly all of which died standing: trunks and branches without leaves. (`THICKET` in `lib.rs`)

**How is a horror made?** From one number. The last three figures are its size and the rest everything else: which of six plans its body follows, how many limbs and heads it has, what sort of head, and whether it has ribs, spines, horns or feelers. It is one skin on up to seventy bones, one thing to draw. (`horrors.rs`, `heads.rs`) What it does is kept apart from how it is drawn: `MINDS` in `fiends.js` changes a few plain things about it, `BENDS` in `writhe.js` only reads them.

**Is it fair?** Nothing comes for the first while after arriving, nor nearer than 28 metres. It stands, then follows, before it runs; two in three stop while they are looked at. The run is about as fast as one's own and does not last. Daylight, a lamp, a wall too high to reach up or anything solid between will do. The fire one starts by never goes out, even when the wood has grown over it, and whoever is caught alone wakes at dawn.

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

**What is not in the grammar?** Besides the few fixed things listed at the end, what has to be worked out rather than chosen. Which walls two rooms share, where a door can go, stairs that fit and leave headroom, and a place for a table that blocks nobody (`plan.rs`, `room.rs`): each is tried and checked, and thought out again if it shuts anything in. And what the years did: fire, siege stones, bricked-up doors (`town.rs`, `house.rs`).

**How is a wall climbable?** About one stone to each square metre stands out far enough to hold, spread evenly. Those stones, and all that dresses a front, are for hands only, and never catch somebody falling. (`Kit::wall`)

**How does the page know what a thing is?** Each block carries the number of its name, and the place's JSON lists the names as `pieces`: the rules that led to it, as `house/wing/roof/ridge`.

## How the world keeps its secrets

This follows [Designing for a Sense of Mystery and Wonder](https://blog.runevision.com/2021/02/designing-for-sense-of-mystery-and.html): mystery is not knowing what one will find, and it dies as soon as the world can be read as a system.

**What is a secret?** Three things chosen apart: something shut (a door in a building, a slab, a cairn, a bank of earth), what opens it, and what is behind. `trick`, `bench_trick` and `loose_trick` in the grammar say what opens things, `outcome` and `loose_outcome` what is there. They are marked `by nobody`, which means that no people bends them, so knowing a people tells you nothing. Any opens any, and hides any: gifts and bags, but also somebody's home, another way out, a glass left pointing at some other place, a parcel to carry, water that runs again, lamps that light down the road, a spring to rest at, a room with a history, or a chest somebody else got to first.

**Why is it not a lottery?** It is all settled by the seed. What you learn about a place stays true of that place, today and in a saved game. (`sites.rs`)

**How can a place not say what it is?** What a place is for (`vault`, `sky`, `holy`, `great` …) only leans on the choices. All draw on the same forms, under `place:`: mounds, towers, courts, rings of stone, causeways, and on the same buildings, under `stands`. The label names what can be seen, never the purpose. A farm may have a mound behind it, or a stretch of wall in its barn that is not quite the colour of the rest.

**What must stay plain?** How to act. The dot grows, the label says what the thing under it is and what a hand would do to it. What a puzzle wants is shown in the place: a picture whole on one wall and in pieces on another, bells drawn in the order they are struck, a plate of the same shape and colour with the marks to count, a balance that leans.

**How is a puzzle added?** Give it `Works` in `puzzle.rs`: where it starts, what a knob does, when it is done. `prove` goes through every state one can get into, gives the fewest moves, and says if any state is a trap. Build it in `tricks.rs`, saying how much room it takes and what clues it needs; the building finds room for both where one can get to before the door opens. Act it out in `WORK` in `site/puzzles.js`. Then give it a weight in the grammar.

**How is an outcome added?** Write a rule `found_…` for a room and `lies_…` for out of doors, and name it in `outcome` and `loose_outcome`. `find` in any rule asks for something to be found there; `after` holds back whatever follows it until the place's secret is done, and `until` takes it away, so a bridge, a fountain or a row of lamps needs nothing but the grammar.

**How is there anything underground, when the ground is one surface?** There is not. Rooms stand on the ground like any others, and a body tagged `buried` has earth or stone heaped against and over it, in steps, with a cutting to every door. So a barrow is a house with a plan of its own, and a stepped pyramid is a barrow heaped in stone. (`House::heap`)

**How do inside and outside meet?** A room behind a shut door may have another door that opens only from inside. Town walls have such doors too, or a few stones that can be pushed. Houses may have a back door. Towers and mounds can be got on to from outside.

**When is a pattern broken?** Some two and a half kilometres from home and further, in about one place in sixteen: the Makers' own hand in an ordinary farm, a place built for somebody half as big again, one with every lamp lit, the tables laid, and nobody there. `breaks` in the grammar says how often.

**How do we know?** `cargo test --release --test places -- --nocapture` prints which outcome came of which curiosity, which form was which kind, how well the best guess does, and how many places have more than one way in, and fails if any of it slips. It also walks, and climbs, to everything that can be used in some hundreds of places.

**What is still fixed by hand?** The beacon a walk begins at, the table with the land carved on it, hot springs, the shapes of bags, gifts and the moving parts of puzzles, and what the years do to a town. A place has one parcel at most, because the page keeps count by the place.
