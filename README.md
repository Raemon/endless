# endless

**The long way round**: an infinite first-person walking simulator that runs in the browser.

![Dusk over a lake, a view across savanna to snow peaks, an old waterworks, and a forest of giant trees](docs/views.jpg)

The country is generated as you walk, from a seed, with no edge. Rain has cut gullies into the hills, rivers run downhill into lakes, and climate decides what grows where. Where a hillside is too steep to walk it breaks into cliffs, and those you climb, one hand at a time. Weather drifts on the wind, herds graze and drink, hunters follow them.

People settled where there was something worth having, and their towns have been through things since: fires, floods, sieges, good years, new rulers. You can read it in the walls. Every world is rolled with laws of its own: how high, how wet, how old, how crowded, how strange.

Do not fall.

## Run it

No build is needed; `site/` is a static page.

```sh
python3 -m http.server -d site 8000
```

Then open http://localhost:8000. It needs WebGL 2. The page opens at once on a picture of where you left off, or of a place that shows what each kind of world is like, and begins no world until you start one. While you look, the workers make ready what is near there, and the browser keeps it for next time. It offers the world you last went to, unless the address names another. The address holds the world you are in: `#w12345` is a seed, and `#w12345.r90.x80` is the same seed with relief at 90% and strangeness at 80%. The letters are `r` relief, `c` cliffs, `h` warmth, `m` rain, `s` sea, `p` people, `a` age, `x` strangeness; the sliders on the title page set them. `.u1` at the end makes it a mountain to climb and `.n1` a haunted world, as do Mountain and Horror on the title page.

| Key | Does |
| --- | --- |
| W A S D, mouse | walk, look; on a wall, climb |
| Shift, Space | run, jump; on a wall, hold Space and let go to leap, which takes half your strength and can be done once before you next stand on something |
| Left and right click | take hold with that hand, or let go with it; the last hand holding on is let go only with Ctrl. On a wall Q and E do the same |
| Ctrl or C | crouch; on a wall, let go with both hands; at the edge of a drop, crouch and click to lower yourself over it |
| E | use, take, give |
| Q, R | use what is in your hand, change to the next thing |
| Z | sit, and let time pass |
| V, wheel | see yourself from behind |
| M | sound on or off |
| Esc | pause; sound, mouse and graphics settings. Click the line in the bottom left to copy the moment, for reporting what is wrong with it |

You start able to carry one thing. Belts, satchels and packs are out there. If a fall kills you, you come back at the last place you rested, without any parcel you were carrying.

There are on-screen controls for touch.

**Mountain** is an island that is one mountain, seven or eight hundred metres high. You start on its shore with the summit in sight, and there is no trail: go up wherever you can. Woods give way to firs, scrub, flowers and snow. Cliffs run right round it, so nobody gets to the top without climbing; there are crags to scramble over, clefts to jump, and caves that lead through the cliffs, where you crawl, climb and run along walls. Some were cut by people, whose ruins stand about on the slopes. A fall kills you or can be climbed out of. If it kills you, you come back to the last open ground you stood on.

**Horror** is another way to play any world. You start on a coast, with a wood a short walk inland. The further in, and the more days go by, the worse it is, and it creeps outward. Things come out of the dark, by night or under the thickest trees, and hunt. They will not go into light: daylight, a lamp, a fire, and by day a clearing. The fire you start by never goes out. If one catches you, you wake at dawn at the last place you rested; in company, whatever the hour.

Nothing in the world explains itself in words. The small line in the bottom left says what the middle of the view rests on, how far off it is and what the place is called, and what E would do to it. Dots in the bottom right are what you have room for: filled, in hand (yellow), a parcel (square), with an arrow towards whoever is waiting for it.

## Walk together

Whoever opens the same address walks in the same world, up to twelve at once, when the page is served by `server/` and not as plain files. "Invite" gives you the address to send.

```sh
npm ci --prefix server
```

```sh
npm start --prefix server
```

Then open http://localhost:8000 in two windows.

Shared are the time of day, the weather, animals, horrors, lightning, what has been opened or taken, how far a puzzle has been turned, and tools on the ground. Your bag, your errand and where you last rested are your own. Loose boulders, birds and the glider are not shared. Time goes at the mean of what the walkers ask for, so sitting hurries it fully only when all sit. Pausing stops only you.

What you opened in a world on your own is open for whoever you then walk there with.

### On Render

`render.yaml` describes the one web service it takes: in the dashboard choose New, Blueprint, and this repository. After that each push to `main` that passes its checks is deployed.

- Never more than one instance: what a world's walkers share is in its memory. If that is lost, their own saves put it back together.
- Free services sleep after 15 minutes with nobody there, and take about a minute to wake.
- Render allows a free workspace only so much outgoing traffic in a month, 5 GB when this was written. Four people close together use up to 50 KB a second, and a first visit about 1 MB.
- It serves the `site/generator.js` and `site/climber.js` that are committed, so commit them after `./build.sh`.

## How it fits together

Rust decides what exists; JavaScript draws it; the climber, in TypeScript, moves about in it. The generator is compiled to WebAssembly and runs in a few web workers. The page asks the squares of ground it has loaded, not the generator, how high the ground is. [docs/design.md](docs/design.md) says why things are the way they are.

| Generator (`gen/src/`) | |
| --- | --- |
| `laws.rs` | what a whole world is like |
| `world.rs` | geology, erosion, rivers, climate, where sites and roads go |
| `people.rs` | domains, why each town was founded, its history, who lives there and what they build with |
| `world.grammar` | the rules everything people build grows from: towns, houses, roofs, windows, furniture, places in the country and what is hidden in them. Edit this to change how the world is built |
| `grammar.rs`, `grow.rs` | reading those rules, and a people's custom in choosing between them; turning them into blocks |
| `plan.rs`, `house.rs`, `roof.rs`, `room.rs` | a building: rooms, doors and stairs; its walls and floors; its roofs; places for furniture |
| `town.rs`, `places.rs`, `outdoors.rs` | towns; every other place the grammar lays out, and what is to be found there; beacons, map tables and hot springs |
| `kit.rs` | blocks, and walls made of them |
| `sites.rs` | puts a place together and hands it to the page |
| `puzzle.rs`, `tricks.rs`, `mill.rs` | makes puzzles, proves them, and keeps the ones worth solving; builds them with their clues; water and its channels |
| `ways.rs` | what stands by the roads and in the open between places, and shows how far it is to town |
| `relief.rs` | how water wears a mountain to its shape, and how its beds make cliffs, crags and slopes |
| `mountain.rs` | in a world to climb: the island, and what grows how high on it |
| `caves.rs` | caves, clefts and ruins |
| `crags.rs` | rock faces: the stones they are made of, and what there is to hold |
| `habit.rs` | how a world, a region, a species and one plant or person each bend what they are made by |
| `flora.rs`, `shoot.rs`, `spray.rs` | which plants grow where, how one grows, how its leaves and flowers are drawn |
| `fauna.rs`, `creatures.rs` | animals; people and birds |
| `haunt.rs`, `horrors.rs`, `heads.rs`, `growths.rs` | in a haunted world: the coast one starts on, and the wood; what walks there; what grows there, and the fire |
| `rocks.rs`, `tools.rs` | loose stones; the Makers' tools, and parcels |
| `words.rs` | names, and where errands go |
| `tex.rs`, `mesh.rs`, `noise.rs` | close-up materials, mesh building, noise and chance |
| `shared.rs` | numbers and lists the page must know too |
| `lib.rs` | the functions the page calls, and tests of the land; `gen/tests/` has those of buildings and places |

| Page (`site/`) | |
| --- | --- |
| `generator.js`, `climber.js` | built, not written: see below |
| `gen.js` | runs the WebAssembly: `Gen.ask` a worker, or `Gen.now` |
| `shape.js` | runs in the workers too: makes what the generator builds ready to draw and stand on |
| `settings.js` | everything about quality, sound and handling, in one object; presets; Auto |
| `look.js` | materials, shapes, sky, water, grass, post-processing |
| `green.js` | plants: their leaf sheets, what tells one from the next, the pictures that stand for far trees |
| `sound.js` | all sound, synthesised live, but for what is in `climbing.mp3` |
| `exert.js` | hands and feet on rock, and a climber's voice: what is heard of each move, and how often |
| `stage.js` | the clock, the renderer and its lights, where things are, how they come and go |
| `mist.js` | the mist one arrives in, which hides what has not come yet |
| `land.js` | streaming ground and plants; what the ground is like |
| `sites.js` | streaming the places people made; what of them is solid; what they do on their own |
| `rock.js` | streaming rock faces, and how they come and go unseen |
| `skin.js` | keeping a head, and the camera, out of what is drawn; and what that hides |
| `herd.js` | drawing animals, each with its own build and coat |
| `life.js` | weather, animals, birds, fire, rolling stones |
| `day.js` | time of day, the mood of the country, light |
| `haunt.js`, `rot.js`, `creep.js`, `dread.js` | in a haunted world: how dark and how corrupted a spot is; how that looks; the wood's creeping, and what comes up in it; light, sounds and the fire |
| `fiends.js`, `writhe.js` | what comes out of the dark there, and how it hunts; how its body moves |
| `ascent.js` | in a world to climb: the open ground one comes back to after a fall |
| `bag.js` | carrying, wearing and using tools; errands |
| `walk.js` | the body: walking, climbing, falling |
| `puzzles.js` | acting out the puzzles, and what they open |
| `use.js` | what can be used, and what using it does |
| `label.js` | the line in the corner: what the view rests on |
| `link.js` | the line to the server, if there is one |
| `postures.js` | how a body stands, as bytes |
| `friends.js` | the others, drawn, and the arrows to them |
| `company.js` | what walkers in one world share: things opened, time, weather |
| `minding.js`, `herds.js`, `hordes.js` | who minds what lives there, and tells the others; animals; horrors |
| `moment.js` | where they are and all that goes on there, as text to copy, and going back to it |
| `pause.js`, `input.js` | pausing, and the pane of settings; keys, mouse and fingers |
| `tailor.js` | has a worker make the climber's clothes and head |
| `game.js` | what happens in each frame, in order; coming to a place |
| `ahead.js` | what is made before it is asked for, and kept in the browser |
| `shown.js` | where each kind of world is shown from; written, like the pictures, by `tests/portraits.py` |
| `worlds.js` | the title page: rolling a world, going there, the address, saving |

`server/` serves the page and joins those in the same world: `rooms.js` is what they share, `index.js` the connections, `pages.js` the page.

`climber/` is the body, hands and movement, brought over from Raemon/climbing and funwalking; its README says what is whose.

## Change it

Editing the page needs no build. After changing the Rust or the climber, rebuild `site/generator.js` and `site/climber.js`:

```sh
rustup target add wasm32-unknown-unknown
./build.sh
```

Pushing to `main` tests it, builds it and puts it on GitHub Pages (`.github/workflows/pages.yml`). This needs Settings → Pages → Source set to "GitHub Actions" once.

To check the grammar alone, in a second: `cd gen && cargo run --example reads`.

To see what people build without the browser, quickly and plainly lit (picture, kinds or forms of place, worlds, how many of each, and a height to cut them open at):

```sh
cd gen && cargo run --release --example look -- towns.ppm Town 1,2,3 1
cd gen && cargo run --release --example look -- places.ppm mound_alone,standing_ring 1,2 1
```

`python3 tests/looks.py towns.png Town 1,2,3 above,street,room` does it in the game's own light, and `python3 tests/looks.py bells.png bells 1,2,3 work` shows a kind of puzzle. `python3 tests/visit.py visit.png 7 -1,0` goes to a place in the country, does what is to be done there, and takes a picture at each step; `python3 tests/approach.py out.png 7 -1,0` shows a place as somebody walking up to it sees it. `node tests/towns.js` counts blocks and times the building.

To go back to a moment that somebody copied from the bottom left of the pane: `python3 tests/replay.py moment.txt out.png` takes a picture of it, and with a piece of script after that does what it says there and takes another. It warns if the moment is from another version than this. What is left out is listed at the top of `site/moment.js`; chance is, so what follows can differ.

To look at the land from above without the browser (seed, x, z, metres across, pixels, output):

```sh
cd gen && cargo run --release --example map -- 7 0 0 5000 1000 map.ppm
```

To look at a steep place without the browser (seed, relief, cliffs, kind of country, output, views):

```sh
cd gen && cargo build --release --examples && target/release/examples/rock_view 7 .8 .9 1 rock.ppm far,foot,side
```

`cliffs` lists such places, `rock_time` says how long their rock takes to make, and `tests/looks_rock.py` photographs them in the real page.

`vista` draws the land as somebody sees it in a second or two, without its stones: `cargo run --release --example vista -- 7 out.ppm u b` is world 7's mountain from the beach. `steep` says how much of a mountain is slope and how much wall, `ways_up` how much has to be climbed on the easiest way up, `caves` where the caves are, and `squeeze` what stands in the way of somebody crawling into them.

`stops` says how far one walks in a world before coming to the next thing: `cargo run --release --example stops -- 1,2,3`.

To see the leaves and flowers of a world's plants the same way (seed, output, strangeness): `cargo run --release --example leaves -- 7 leaves.ppm 60`.

## Test it

```sh
cd gen && cargo test --release
```

These check, among other things, that every puzzle can be solved and none can be got stuck in, that roads lead to towns, that cliffs can be climbed from foot to top, that rivers never rise downstream, lakes lie flat, and the ground has no tears in it; and of what is built, that no two buildings are alike, that peoples build differently, that nothing overlaps, flickers or hangs in the air, and that every room can be walked to; and of places, that whatever is to be found there can be got to, and that nothing about a place gives away what it holds.

The scripts in `tests/` play the game in headless Chrome and print what happened. Each takes less than a minute, or comes in parts that do; `all.py` has the list and runs them side by side. They need Python with `playwright` and `pillow`, and a Chromium from `playwright install chromium`.

```sh
cd tests && python3 names.py && python3 all.py
```

`all.py mountain` runs those with that word in them.

`company.py` puts two people in one world through the real server, and takes `people`, `things` or `animals` to do a part of it (first `npm ci --prefix server`). `npm test --prefix server` tests the server alone.

`python3 frames.py` measures instead: how long each frame keeps the page's thread busy, and what the slowest were doing.

`python3 count.py` counts draws, triangles and memory, and `node measure_gen.js` times the generator. `node same.js` prints a fingerprint of all the generator makes, over a spread of worlds: after a change that should alter nothing, compare it with the build before. `python3 looks_nature.py trees` makes a sheet of pictures to judge by eye; its first lines say what else it can show.
