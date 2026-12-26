# endless

**The long way round**: an infinite first-person walking simulator that runs in the browser.

![Dusk over a lake, a view across savanna to snow peaks, an old waterworks, and a forest of giant trees](docs/views.jpg)

The country is generated as you walk, from a seed, with no edge. Rain has cut gullies into the hills, rivers run downhill into lakes, and climate decides what grows where. Weather drifts on the wind, herds graze and drink, hunters follow them, lightning finds the tallest thing about, and stones roll wherever the hill sends them. You choose where to go, which two odd objects to carry, and whose parcel to deliver.

## Run it

No build is needed; `site/` is a static page.

```sh
python3 -m http.server -d site 8000
```

Then open http://localhost:8000. It needs WebGL 2 and a network connection, because three.js and the font load from CDNs. Add `#w12345` to the address to walk a particular world.

| Key | Does |
| --- | --- |
| W A S D, mouse | walk, look |
| Shift, Space | run, jump |
| E or click | touch, take, talk |
| Q and R | use what is in your left and right hand |
| C | sit, and let time pass |
| M | sound on or off |

There are on-screen controls for touch.

## How it fits together

Rust decides what exists; JavaScript draws it and lets you walk about in it. The generator is compiled to WebAssembly and runs in a few web workers, with one more copy on the main thread for quick questions such as "how high is the ground here?".

| Generator (`gen/src/`) | |
| --- | --- |
| `world.rs` | geology, erosion, rivers, climate, where sites and paths go |
| `flora.rs`, `fauna.rs`, `creatures.rs` | plants, animals, people |
| `sites.rs`, `monument.rs`, `riddle.rs` | landmarks, ruins, puzzles |
| `words.rs` | names, tales, letters, errands |
| `tex.rs`, `mesh.rs`, `noise.rs` | close-up materials, mesh building, noise |
| `lib.rs` | the functions the page calls, and the tests |

| Page (`site/`) | |
| --- | --- |
| `gen.js`, `generator.js` | runs the WebAssembly; `generator.js` is built, not written |
| `look.js` | materials, sky, water, grass, post-processing |
| `land.js` | streaming terrain, plants and sites |
| `life.js` | weather, animals, birds, fire, rolling stones |
| `sound.js` | all sound, synthesised live |
| `game.js` | moving, looking, carrying, puzzles, time of day |

## Change it

Editing the page needs no build. After changing the Rust, rebuild `site/generator.js`:

```sh
rustup target add wasm32-unknown-unknown
./build.sh
```

To look at the land from above without the browser (seed, x, z, metres across, pixels, output):

```sh
cd gen && cargo run --release --example map -- 7 0 0 5000 1000 map.ppm
```

## Test it

```sh
cd gen && cargo test --release
```

These check, among other things, that every riddle has exactly one answer, rivers never rise downstream, lakes lie flat, and the ground has no tears in it.

The scripts in `tests/` play the game in headless Chrome and print what happened. They need Python with `playwright` and `pillow`, a Chromium from `playwright install chromium`, and `npm`.

```sh
cd tests && python3 puzzles.py && python3 climb.py && python3 chains.py
```
