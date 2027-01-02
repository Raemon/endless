// All sound is made here, live, but for hands and feet on rock and a climber's voice, which are cut from `climbing.mp3`. Each region gets its own scale and root.
// No steady noise with any treble in it, for that sounds like a broken speaker. Rumble may go on; anything brighter is many small drops, bubbles or leaves.
const Snd = (() => {
  const { sin, exp, pow, floor, min, max, sqrt, PI } = Math;
  const SCALES = [[0, 2, 4, 7, 9], [0, 3, 5, 7, 10], [0, 2, 5, 7, 9], [0, 2, 3, 7, 8], [0, 4, 6, 7, 11], [0, 2, 4, 6, 9]];
  let ac, out, wet, room, shore, hiss, root = 196, scale = SCALES[0], song = 0, held = false, stopping;

  /** Chance of its own, so that sound does not use up the numbers of `Math.random`, which the tests seed. */
  let luck = Date.now() | 0;
  const chance = () => { luck = luck + 0x6D2B79F5 | 0; let t = Math.imul(luck ^ luck >>> 15, 1 | luck); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  const noise = () => chance() * 2 - 1, between = (a, b) => a + (b - a) * chance(), ease = (a, b, x) => { const t = min(1, max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
  const sideways = pan => { const p = ac.createStereoPanner(); p.pan.value = max(-1, min(1, pan)); return p; };
  const gainOf = v => { const g = ac.createGain(); g.gain.value = v; return g; };
  /** Silent, then up to `v` by `up` seconds after `t`, and from `down` dying away. */
  const swelling = (t, v, up, down, dying) => { const g = gainOf(0); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v, t + up); g.gain.setTargetAtTime(0, t + down, dying); return g; };
  const filterOf = (type, f, q = .5) => { const b = ac.createBiquadFilter(); b.type = type; b.frequency.value = f; b.Q.value = q; return b; };
  const buffer = (channels, s, fill, rate = ac.sampleRate) => { const b = ac.createBuffer(channels, floor(rate * s), rate); for (let c = 0; c < channels; c++) fill(b.getChannelData(c), c); return b; };

  /* ---- What loops are made of ---- */

  const COARSE = 16000; // samples a second: enough, since every loop is low-passed, and quick to make
  /** Noise that is all rumble. Gone round twice, so that its end runs into its beginning. */
  const rumble = s => buffer(2, s, d => { const n = d.length, white = Float32Array.from(d, noise); let v = 0; for (let i = 0; i < n * 2; i++) d[i % n] = v = v * .986 + white[i % n] * .116; }, COARSE);
  /** So many little sounds a second, strewn about from left to right, most of them faint. `grain` gives one: how long it is, and what it is like so many seconds in. */
  const strewn = (s, perSecond, grain) => {
    const b = ac.createBuffer(2, COARSE * s, COARSE), [L, R] = [b.getChannelData(0), b.getChannelData(1)], n = L.length;
    for (let k = 0; k < s * perSecond; k++) {
      const at = floor(chance() * n), { len, wave } = grain(), m = floor(len * COARSE), loud = .08 + .92 * chance() ** 5, left = chance();
      for (let i = 0; i < m; i++) { const v = wave(i / COARSE) * loud, j = (at + i) % n; L[j] += v * sqrt(left); R[j] += v * sqrt(1 - left); }
    }
    return b;
  };
  /** A ringing that rises as it dies: water closing over a bubble of air. */
  const bubble = (low, high, longest) => () => { const f = low * pow(high / low, chance()), rise = between(.5, 3), die = between(.3, 1) * longest; return { len: die * 4, wave: t => sin(2 * PI * f * t * (1 + rise * t)) * exp(-t / die) * min(1, t * 400) }; };
  /** A leaf brushing another. */
  const brush = () => { const len = between(.015, .07), soft = between(.1, .5); let v = 0; return { len, wave: t => { v = v * soft + noise() * (1 - soft); return v * sin(PI * t / len) ** 2; } }; };

  /** Something that goes on and on, silent until told otherwise. */
  function loop(b, f) { const s = ac.createBufferSource(), tone = filterOf('lowpass', f), g = gainOf(0); s.buffer = b; s.loop = true; s.connect(tone).connect(g).connect(out); s.start(); return (v, hz = f) => { g.gain.setTargetAtTime(v, ac.currentTime, .5); tone.frequency.setTargetAtTime(hz, ac.currentTime, .5); }; }

  /* ---- What is heard of a place, without anything having been done ---- */

  let loops, swellEnds = 0; const due = {};
  /** Whether it is time for a thing again. The first time is a while off too. */
  const isTime = (what, from, to) => { const t = ac.currentTime, was = due[what]; if (t < was) return false; due[what] = t + between(from, to) * (was === undefined ? chance() : 1); return was !== undefined; };

  /** A wave running up a shore, or only lapping at it. */
  function breaker(v, len) {
    const t = ac.currentTime, s = ac.createBufferSource(), f = filterOf('lowpass', 200), g = swelling(t, v, len * .4, len * .4, len * .16), p = sideways(between(-.6, .6));
    s.buffer = loops.rumble; s.loop = true;
    f.frequency.setValueAtTime(220, t); f.frequency.exponentialRampToValueAtTime(750, t + len * .4); f.frequency.exponentialRampToValueAtTime(260, t + len);
    s.connect(f).connect(g).connect(p).connect(shore); s.start(t, chance() * 8); s.stop(t + len * 1.5);
  }
  /** One sung sound, gliding between pitches. `far` is from 0, at hand, to 1, across a valley: all echo. */
  function sing(pitches, len, v, pan, far, when = 0, type = 'sine') {
    const t = ac.currentTime + when, o = ac.createOscillator(), g = swelling(t, v, len * .3, len * .5, len * .16), p = sideways(pan);
    o.type = type; o.frequency.setValueAtTime(pitches[0], t); pitches.slice(1).forEach((f, i, all) => o.frequency.exponentialRampToValueAtTime(f, t + len * (i + 1) / all.length));
    o.connect(g).connect(p).connect(wet); p.connect(gainOf(1 - far)).connect(out); o.start(t); o.stop(t + len * 1.6);
  }
  const drip = () => { const f = between(700, 1500); sing([f, f * 1.5], .07, between(.01, .035), between(-.9, .9), .5); if (chance() < .3) sing([f * 1.2, f * 1.7], .05, .01, between(-.9, .9), .6, between(.12, .3)); };
  const owl = () => { const f = between(330, 420), pan = between(-.9, .9); [0, .55, .8].forEach((t, i) => sing([f * .96, f, f * .93], i === 2 ? .6 : .22, .022, pan, .8, t)); };
  /** One cricket says a few words, and is quiet again. */
  function cricket() { const f = between(2300, 2900), pan = between(-1, 1), v = between(.006, .014), n = floor(between(2, 6)); for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) sing([f, f * 1.01], .03, v, pan, .6, i * .5 + k * .045); }
  const frog = () => { const f = between(150, 230), pan = between(-.9, .9); for (let i = 0, n = floor(between(1, 4)); i < n; i++) sing([f, f * 1.25, f * 1.1], .16, .014, pan, .6, i * .34, 'triangle'); };
  /** A slow chord that comes up out of nothing and goes again, and sometimes a few notes over it. */
  function swell(v) {
    const t = ac.currentTime, tone = filterOf('lowpass', 650), up = between(4, 6), g = swelling(t, v, up, up + 1, 2.6), steps = [0, [2, 3][floor(chance() * 2)], scale.length, scale.length + [1, 2, 4][floor(chance() * 3)]];
    tone.connect(g).connect(out); g.connect(wet); swellEnds = t + up + 12;
    steps.forEach((n, i) => { for (const off of [-.0015, .0015]) { const o = ac.createOscillator(), q = gainOf([.5, .4, .3, .2][i]), p = sideways(off * 250); o.type = i % 2 ? 'triangle' : 'sine'; o.frequency.value = S.f(n) * (1 + off); o.connect(q).connect(p).connect(tone); o.start(t); o.stop(t + up + 18); } });
    if (chance() < .5) for (let i = 0, n = floor(between(2, 5)), at = up; i < n; i++, at += between(.7, 2)) S.note(scale.length + floor(chance() * 6), .025, between(-.6, .6), 0, at);
  }

  /** Where each take is in `climbing.mp3`: from when, and for how long, in seconds. */
  const TAKES = {
    grunt: [[.15, .24], [.54, .24], [.93, .24], [1.32, .24], [1.71, .24], [2.1, .24], [2.49, .24], [2.88, .24], [3.27, .24]],
    heave: [[3.66, .43], [4.24, .4], [4.79, .32], [5.26, .33]],
    hup: [[5.74, .28], [6.17, .31], [6.63, .24], [7.02, .22], [7.39, .22], [7.76, .3]],
    breath: [[8.21, .27], [8.63, .3], [9.08, .26], [9.49, .19], [9.83, .2]],
    gasp: [[10.18, .26], [10.59, .28], [11.02, .3], [11.47, .26]],
    pant: [[11.88, .5], [12.53, .85], [13.53, 1.05]],
    grip: [[14.73, .2], [15.08, .2], [15.43, .2], [15.78, .2], [16.13, .2], [16.48, .2], [16.83, .2]],
    scrape: [[17.18, .3], [17.63, .38], [18.16, .28], [18.59, .42], [19.16, .25], [19.56, .33], [20.04, .45]],
    foot: [[20.64, .2], [20.99, .25], [21.39, .2], [21.74, .24], [22.13, .2], [22.48, .25], [22.88, .25]],
    grit: [[23.28, .5], [23.93, .55], [24.63, .55], [25.33, .45], [25.93, .5]],
  }, FIRST_HEARD = .172;
  let recorded, late = 0; const unplayed = {}, last = {};
  /** Some browsers leave in the silence that an mp3 begins with, so everything in it is that much later. */
  async function loadTakes() {
    try { recorded = await ac.decodeAudioData(await (await fetch('climbing.mp3')).arrayBuffer()); } catch { return; } // and do without
    late = max(0, recorded.getChannelData(0).findIndex(v => v > .02 || v < -.02) / recorded.sampleRate - FIRST_HEARD);
  }
  /** One of them by chance, but never the same twice running, and the others before it comes again. */
  const drawn = what => { if (!unplayed[what]?.length) unplayed[what] = TAKES[what].filter(t => t !== last[what]); return last[what] = unplayed[what].splice(floor(chance() * unplayed[what].length), 1)[0]; };

  /** How high a knock about a pitch may reach. However low it is, some of it must be what small speakers can play. */
  const DULL = f => max(600, f * 2.2);

  const pause = () => new Promise(r => setTimeout(r));
  async function makeLoops() {
    const low = rumble(9), made = { rumble: low, wind: loop(low, 300), patter: loop(low, 700), rush: loop(low, 420) };
    await pause(); made.leaves = loop(strewn(7, 260, brush), 3200);
    await pause(); made.rain = loop(strewn(7, 130, () => chance() < .3 ? bubble(900, 3200, .008)() : brush()), 2600);
    await pause(); made.stream = loop(strewn(8, 75, bubble(260, 1300, .035)), 1800);
    loops = made;
  }

  /** Wind, which comes in gusts with nothing between them unless it blows hard, rain and running water. */
  function goOn({ rain, wind, woods, stream, roof, cave }, open) {
    const t = ac.currentTime, gusts = .5 + .3 * sin(t * .41 + 2 * sin(t * .083)) + .2 * sin(t * .97 + 1.3 * sin(t * .19));
    const gust = ease(.2, .95, wind) * ease(.62 - wind * .5, 1, gusts) * open, running = stream * (1 - .8 * cave) * (1 - .6 * roof);
    loops.wind(gust * .17, 170 + 330 * gust);
    loops.leaves(gust * woods * .12, 1700 + 1500 * gust);
    loops.rain(rain * .2 * (1 - cave) * (1 - .6 * roof), 2600 - 1900 * max(roof, cave));
    loops.patter(rain * .025 * (1 - cave), 700 - 350 * roof);
    loops.stream(running * .16, 1800 - 1000 * roof);
    loops.rush(running * running * .07);
    shore.gain.setTargetAtTime(open, t, .5);
    room.gain.setTargetAtTime(.05 + .2 * roof + .6 * cave, t, .5);
  }
  function breakOrDrip({ sea, lake, wind, cave }) {
    if (sea > .05 && isTime('sea', 6, 11)) breaker(.2 * sea * (.6 + .6 * wind), between(5, 7));
    if (lake > .1 && isTime('lake', 4, 10)) breaker(.05 * lake * (.5 + wind), between(1.4, 2.4));
    if (cave > .5 && isTime('drip', 2, 9)) drip();
  }
  function callOut({ wind, woods, day, dawn, night, warm, damp }, alive) {
    if (isTime('bird', 3, 11) && chance() < alive * day * (.2 + woods) * (1 + dawn) * (1 - .5 * wind)) S.birdsong(between(-1, 1), song % 9973 + floor(chance() * 3), between(.35, .9));
    if (isTime('cricket', 2.5, 8) && chance() < alive * night * warm) cricket();
    if (isTime('frog', 3, 12) && chance() < alive * night * warm * damp) frog();
    if (isTime('owl', 25, 70) && chance() < alive * night * min(1, woods * 2)) owl();
  }

  const S = {
    /** Only this may need somebody's click. The loops take longer to make, and come one by one after it; `ready` is when they have. */
    start() {
      if (ac) return;
      const A = window.AudioContext || window.webkitAudioContext; if (!A) return;
      ac = new A(); out = gainOf(0);
      const cp = ac.createDynamicsCompressor(); cp.threshold.value = -16; cp.ratio.value = 4; cp.attack.value = .004; cp.release.value = .3; // it also lifts everything a little, all the time: every loudness here counts on that
      out.connect(cp).connect(ac.destination);
      hiss = buffer(1, 2, d => { for (let i = 0; i < d.length; i++) d[i] = noise(); });
      // an echo loses its brightness first
      wet = ac.createConvolver(); wet.buffer = buffer(2, 3.2, d => { let v = 0; for (let i = 0; i < d.length; i++) { const k = i / d.length, dull = .55 + .42 * sqrt(k); v = v * dull + noise() * sqrt(1 - dull * dull); d[i] = v * pow(1 - k, 2.8) * min(1, i / 400); } });
      wet.connect(gainOf(.5)).connect(out); shore = gainOf(1); shore.connect(out); room = gainOf(.05); room.connect(wet);
      S.volume(Q.volume); S.ready = Promise.all([makeLoops(), loadTakes()]);
    },
    volume(v) { out?.gain.setTargetAtTime(held ? 0 : .8 * v, ac.currentTime, .06); },
    /** Fades out and stops the clock that sounds are played by, or starts it again. */
    hush(on) { held = on; if (!ac) return; clearTimeout(stopping); if (on) stopping = setTimeout(() => ac.suspend(), 350); else ac.resume(); S.volume(Q.volume); },
    /** Another country has another key and other birds, and soon a swell of its own. */
    region(seed) { if (seed === song) return; song = seed; root = 110 * pow(2, [0, 2, 3, 5, 7, 8, 10][seed % 7] / 12); scale = SCALES[(seed >> 3) % SCALES.length]; if (ac) due.music = min(due.music ?? Infinity, max(ac.currentTime + 4, swellEnds)); },
    f(n) { const k = scale.length; return root * pow(2, (scale[((n % k) + k) % k] + 12 * floor(n / k)) / 12); },

    /** What a spot sounds like, told ten times a second. All are from 0 to 1; `roof` and `cave` are how shut in one is, and `dread` silences all that lives. */
    ambience(spot) {
      if (!loops || held) return;
      const open = (1 - spot.cave) * (1 - .75 * spot.roof);
      goOn(spot, open); breakOrDrip(spot); callOut(spot, open * (1 - spot.dread) * (1 - spot.rain) * (1 - spot.snow));
      if (isTime('music', 40, 95) && spot.dread < .35) swell(.035 * (1 - .4 * spot.night) * (1 - spot.dread));
    },

    /** One note: scale step, loudness, pan, kind (0 plucked, 1 bell, 2 slow, 3 short), how long from now, and a pitch in place of the step. */
    note(n, v = .2, pan = 0, kind = 0, when = 0, hz) {
      if (!ac || held) return; const t = ac.currentTime + when, f = hz || S.f(n), g = gainOf(0), p = sideways(pan);
      const len = [1.6, 3.2, 5, .5][kind];
      for (const [m, a, ty] of [[[1, 1, 'sine'], [2, .3, 'triangle'], [3.01, .12, 'sine']], [[1, 1, 'sine'], [2.76, .28, 'sine'], [5.4, .08, 'sine']], [[1, 1, 'triangle'], [1.005, .6, 'triangle'], [2, .3, 'sine']], [[1, 1, 'triangle'], [3, .2, 'sine']]][kind]) { const o = ac.createOscillator(), q = ac.createGain(), end = len / sqrt(m); o.type = ty; o.frequency.value = f * m; q.gain.setValueAtTime(a, t); q.gain.exponentialRampToValueAtTime(.001, t + end); o.connect(q); q.connect(g); o.start(t); o.stop(t + end); }
      g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v, t + (kind === 2 ? .4 : .008)); g.connect(p).connect(out); p.connect(wet);
    },
    chord(up = 0) { [0, 2, 4, 5, 7, 9].forEach((n, i) => S.note(n + 5 + up, .1, (i - 2.5) * .25, 1, i * .11)); S.note(0, .14, 0, 2); },
    no() { S.note(-2, .14, 0, 0); S.note(-3, .1, 0, 0, .13); },
    /** A breath of noise about a pitch, which may slide to another: most of what is knocked, scraped or trodden on. Never twice quite the same. */
    puff(freq, v, len, q = 1, end, pan = 0, when = 0) {
      if (!ac || held || v <= 0) return;
      const t = ac.currentTime + when, s = ac.createBufferSource(), f = filterOf('bandpass', freq, q), dull = filterOf('lowpass', DULL(freq)), g = gainOf(0), p = sideways(pan), off = between(.94, 1.06), rise = min(len * .25, freq < 200 ? .012 : .004);
      for (const [a, at] of [[f.frequency, f => f], [dull.frequency, DULL]]) { a.setValueAtTime(at(freq * off), t); if (end) a.exponentialRampToValueAtTime(at(end * off), t + len); }
      g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(2 * v * between(.85, 1.1), t + rise); g.gain.exponentialRampToValueAtTime(.0005, t + len);
      s.buffer = hiss; s.loop = true; s.connect(f).connect(dull).connect(g).connect(p).connect(out); p.connect(room); s.start(t, chance() * 2); s.stop(t + len);
    },
    chance,
    /** A recorded sound of climbing, and whether there is one to play. Each time its pitch and colour are a little other. */
    take(what, v, pan = 0, when = 0) {
      if (!recorded || held) return false;
      const t = ac.currentTime + when, [from, len] = drawn(what), s = ac.createBufferSource(), p = sideways(pan);
      s.buffer = recorded; s.playbackRate.value = between(.95, 1.05);
      s.connect(filterOf('lowpass', between(2800, 5000))).connect(gainOf(v)).connect(p).connect(out); p.connect(room); s.start(t, from + late, len);
      return true;
    },
    /** A foot comes down heel first, then the rest of it: pitch, loudness, length, and how long after. */
    step(wetfoot, big, on) {
      const parts = wetfoot ? [[420, .07, .16, 0], [800, .045, .2, .05]] : { snow: [[500, .05, .09, 0], [1300, .03, .08, .04], [1000, .025, .09, .09]], sand: [[380, .045, .11, 0], [800, .022, .12, .05]], rock: [[240, .07, .05, 0], [1100, .03, .035, .012], [800, .018, .04, .07]], grass: [[190, .07, .08, 0], [900, .016, .09, .03]] }[on || 'grass'];
      const pan = (S.left = !S.left) ? -.1 : .1, hard = (big ? 1.25 : 1) * between(.75, 1.1); for (const [f, v, l, when] of parts) S.puff(f * between(.88, 1.14), v * hard, l, .8, 0, pan, when);
    },
    thunder(v, d, pan = 0) { if (d < 300) S.puff(700, v * .5, .35, .5, 160, pan); S.puff(d < 300 ? 220 : 90, v * .9, d < 300 ? 1.2 : 2.6, .5, 45, pan); S.puff(60, v, 4.2, .4, 30, pan * .5); S.puff(75, v * .5, 3, .5, 35, -pan * .5, .7); S.puff(55, v * .35, 4, .5, 32, 0, 1.9); },
    /** Each kind has its own tune, and sings it a little differently each time. */
    birdsong(pan, kind, far = .5) {
      if (!ac || held) return;
      const own = i => { const s = sin(kind * 12.9 + i * 78.2) * 43758.5; return s - floor(s); }, n = 2 + floor(own(0) * 4), base = (1500 + own(1) * 1300) * between(.97, 1.03), beat = .13 + own(2) * .16;
      for (let i = 0, at = 0; i < n; i++) { const f = base * (.85 + .4 * own(3 + i % 3)), bend = .8 + .45 * own(9 + i % 2), len = beat * (.5 + .6 * own(6 + i)); sing([f, f * sqrt(bend) * 1.06, f * bend], len, .02 * (1.15 - far), pan, far, at); at += beat * between(.95, 1.15); }
    },
    toll(pan = 0) { [1, 2, 2.4, 3, 4.5, 5.33].forEach((m, i) => S.note(0, .2 / (i + 1), pan, 2, 0, 65 * m)); S.note(0, .3, pan, 2, 0, 65); },
    /** What a maker sings to itself, in the key of the country: a breath of it, and then a rest. */
    hum: (() => { let g, p, voices; return (v, pan) => {
      if (!ac || !g && !v) return; const t = ac.currentTime;
      if (!g) { g = gainOf(0); p = sideways(0); voices = [1, .45, .2].map(a => { const o = ac.createOscillator(), q = gainOf(a); o.connect(q).connect(g); o.start(); return o; }); g.connect(p).connect(out); p.connect(wet); }
      voices.forEach((o, i) => o.frequency.setTargetAtTime(root * [1, 1.5, 2.003][i], t, 1)); g.gain.setTargetAtTime(v * max(0, sin(t * .7)) ** 2, t, .25); p.pan.setTargetAtTime(pan, t, .1);
    }; })(),
  };
  return S;
})();
