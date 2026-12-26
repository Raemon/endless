// All sound is made here, live. Each region gets its own scale and root.
const Snd = (() => {
  let ac, out, wet, wind, windG, drone = [], root = 196, scale = [0, 2, 4, 7, 9], muted = false;
  const SC = [[0, 2, 4, 7, 9], [0, 3, 5, 7, 10], [0, 2, 5, 7, 9], [0, 2, 3, 7, 8], [0, 4, 6, 7, 11], [0, 2, 4, 6, 9]];
  const noise = s => { const b = ac.createBuffer(1, ac.sampleRate * s, ac.sampleRate), d = b.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1; return b; };
  let nb;
  const S = {
    start() {
      if (ac) { ac.resume(); return; }
      const A = window.AudioContext || window.webkitAudioContext; if (!A) return;
      ac = new A(); out = ac.createGain(); out.gain.value = .8; const cp = ac.createDynamicsCompressor(); out.connect(cp); cp.connect(ac.destination);
      nb = noise(2);
      const ir = ac.createBuffer(2, ac.sampleRate * 3.2, ac.sampleRate); for (let c = 0; c < 2; c++) { const d = ir.getChannelData(c); for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / d.length, 2.6); }
      wet = ac.createConvolver(); wet.buffer = ir; const wg = ac.createGain(); wg.gain.value = .5; wet.connect(wg); wg.connect(out);
      const w = ac.createBufferSource(); w.buffer = nb; w.loop = true; wind = ac.createBiquadFilter(); wind.type = 'bandpass'; wind.frequency.value = 400; wind.Q.value = .6; windG = ac.createGain(); windG.gain.value = .03; w.connect(wind); wind.connect(windG); windG.connect(out); w.start();
      for (let i = 0; i < 4; i++) { const o = ac.createOscillator(), g = ac.createGain(), f = ac.createBiquadFilter(); o.type = i % 2 ? 'triangle' : 'sine'; f.type = 'lowpass'; f.frequency.value = 700; g.gain.value = 0; o.connect(f); f.connect(g); g.connect(wet); g.connect(out); o.start(); drone.push({ o, g }); }
      S.region(1);
    },
    mute() { muted = !muted; if (out) out.gain.setTargetAtTime(muted ? 0 : .8, ac.currentTime, .1); return muted; },
    region(seed) { root = 110 * Math.pow(2, [0, 2, 3, 5, 7, 8, 10][seed % 7] / 12); scale = SC[(seed >> 3) % SC.length]; if (!ac) return; const t = ac.currentTime; drone.forEach((d, i) => { d.o.frequency.setTargetAtTime(S.f([0, 2, 3, 5][i]) * (i ? 1 : .5), t, 3); d.g.gain.setTargetAtTime([.02, .006, .008, .004][i], t, 4); }); },
    f(n) { const k = scale.length; return root * Math.pow(2, (scale[((n % k) + k) % k] + 12 * Math.floor(n / k)) / 12); },
    /** One plucked note: scale step, loudness, pan, kind. */
    note(n, v = .2, pan = 0, kind = 0, when = 0, hz) {
      if (!ac || muted) return; const t = ac.currentTime + when, f = hz || S.f(n), g = ac.createGain(), p = ac.createStereoPanner(); p.pan.value = Math.max(-1, Math.min(1, pan));
      const len = [1.6, 3.2, 5, .5][kind];
      for (const [m, a, ty] of [[[1, 1, 'sine'], [2, .3, 'triangle'], [3.01, .12, 'sine']], [[1, 1, 'sine'], [2.76, .35, 'sine'], [5.4, .16, 'sine']], [[1, 1, 'triangle'], [1.005, .6, 'triangle'], [2, .3, 'sine']], [[1, 1, 'square'], [1.5, .3, 'sine']]][kind]) { const o = ac.createOscillator(), q = ac.createGain(); o.type = ty; o.frequency.value = f * m; q.gain.setValueAtTime(a, t); q.gain.exponentialRampToValueAtTime(.001, t + len / Math.sqrt(m)); o.connect(q); q.connect(g); o.start(t); o.stop(t + len); }
      g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(v, t + (kind === 2 ? .4 : .006)); g.connect(p); p.connect(out); p.connect(wet);
    },
    chord(up = 0) { [0, 2, 4, 5, 7, 9].forEach((n, i) => S.note(n + 5 + up, .13, (i - 2.5) * .25, 1, i * .11)); S.note(0, .16, 0, 2); },
    no() { S.note(-2, .14, 0, 0); S.note(-3, .1, 0, 0, .13); },
    puff(freq, v, len, q = 1, end) { if (!ac || muted) return; const t = ac.currentTime, s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain(); s.buffer = nb; f.type = 'bandpass'; f.frequency.setValueAtTime(freq, t); if (end) f.frequency.exponentialRampToValueAtTime(end, t + len); f.Q.value = q; g.gain.setValueAtTime(v, t); g.gain.exponentialRampToValueAtTime(.0005, t + len); s.connect(f); f.connect(g); g.connect(out); s.start(t, Math.random()); s.stop(t + len); },
    step(wetfoot, big, on) { const [f, v, l] = wetfoot ? [900, .06, .2] : { snow: [2100, .05, .16], sand: [1300, .035, .13], rock: [1700, .05, .045], grass: [420, .05, .11] }[on || 'grass']; S.puff(f * (.85 + Math.random() * .3), v, l, .8); if (on === 'grass') S.puff(3200, .012, .09, 1); },
    /** Rain, wind in the trees, and running water, each a filtered hiss. */
    weather: (() => { let rn, rv; const mk = (type, f, q) => { const n = ac.createBufferSource(), b = ac.createBiquadFilter(), g = ac.createGain(); n.buffer = nb; n.loop = true; n.playbackRate.value = .7 + Math.random() * .3; b.type = type; b.frequency.value = f; b.Q.value = q; g.gain.value = 0; n.connect(b); b.connect(g); g.connect(out); n.start(); return g; }; return (rain, wind_, river) => { if (!ac) return; if (!rn) { rn = mk('highpass', 2300, .4); rv = mk('bandpass', 620, .45); } const t = ac.currentTime; rn.gain.setTargetAtTime(rain * .09, t, 1); rv.gain.setTargetAtTime(Math.min(.2, river * .11), t, .6); windG.gain.setTargetAtTime(.01 + wind_ * wind_ * .13, t, .8); wind.frequency.setTargetAtTime(260 + wind_ * 420 + 90 * Math.sin(U.uTime.value * .37), t, .8); }; })(),
    thunder(v, d) { S.puff(d < 300 ? 260 : 90, v * .9, d < 300 ? 1.2 : 2.6, .5, 45); S.puff(60, v, 4.2, .4, 30); setTimeout(() => S.puff(75, v * .5, 3, .5, 35), 700); },
    birdsong(pan, kind) { if (!ac || muted) return; const n = 2 + kind % 4, base = 2100 + (kind * 377) % 1900; for (let i = 0; i < n; i++) { const t = ac.currentTime + i * (.11 + (kind % 3) * .05), o = ac.createOscillator(), g = ac.createGain(), p = ac.createStereoPanner(); p.pan.value = pan; o.frequency.setValueAtTime(base * (1 + .12 * ((i * kind) % 3)), t); o.frequency.exponentialRampToValueAtTime(base * (.85 + .3 * ((i + kind) % 2)), t + .08); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(.018, t + .012); g.gain.exponentialRampToValueAtTime(.0004, t + .1); o.connect(g); g.connect(p); p.connect(out); p.connect(wet); o.start(t); o.stop(t + .12); } },
    whale(pan = 0) { if (!ac || muted) return; const t = ac.currentTime, o = ac.createOscillator(), g = ac.createGain(), p = ac.createStereoPanner(); p.pan.value = pan; const b = S.f(0); o.frequency.setValueAtTime(b * .75, t); o.frequency.linearRampToValueAtTime(b * 1.5, t + 1.6); o.frequency.linearRampToValueAtTime(b, t + 3.4); o.frequency.linearRampToValueAtTime(b * 1.12, t + 4.4); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(.13, t + 1); g.gain.linearRampToValueAtTime(0, t + 4.6); o.connect(g); g.connect(p); p.connect(out); p.connect(wet); o.start(t); o.stop(t + 4.8); },
    toll() { [1, 2, 2.4, 3, 4.5, 5.33].forEach((m, i) => S.note(0, .2 / (i + 1), 0, 2, 0, 65 * m)); S.note(0, .3, 0, 2, 0, 65); },
    quack(k) { if (!ac || muted) return; const t = ac.currentTime, o = ac.createOscillator(), f = ac.createBiquadFilter(), g = ac.createGain(); o.type = 'sawtooth'; o.frequency.setValueAtTime(330 * k, t); o.frequency.exponentialRampToValueAtTime(190 * k, t + .16); f.type = 'bandpass'; f.frequency.value = 1100 * k; f.Q.value = 3; g.gain.setValueAtTime(.3, t); g.gain.exponentialRampToValueAtTime(.001, t + .22); o.connect(f); f.connect(g); g.connect(out); o.start(t); o.stop(t + .25); },
    hum: (() => { let o, g, p; return (v, pan) => { if (!ac) return; if (!o) { o = ac.createOscillator(); const o2 = ac.createOscillator(); g = ac.createGain(); p = ac.createStereoPanner(); g.gain.value = 0; o.connect(g); o2.connect(g); g.connect(p); p.connect(out); p.connect(wet); o.start(); o2.start(); o.frequency.value = 220; o2.frequency.value = 331; } g.gain.setTargetAtTime(muted ? 0 : v, ac.currentTime, .15); p.pan.setTargetAtTime(pan, ac.currentTime, .1); }; })(),
    air() {},
  };
  return S;
})();
