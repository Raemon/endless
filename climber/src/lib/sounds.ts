/** What the body makes heard, each a sound of its own. */
export type Noise =
  | "raise"
  | "tap"
  | "grab-palm"
  | "grab-fingers"
  | "lift"
  | "strain"
  | "slip"
  | "guh"
  | "let-go"
  | "land";

/** How many takes of each noise there are (public/sounds/<noise>-<take>.mp3), and how loud each is played. */
const TAKES: Record<Noise, number> = {
  raise: 3,
  tap: 4,
  "grab-palm": 3,
  "grab-fingers": 3,
  lift: 3,
  strain: 3,
  slip: 3,
  guh: 4,
  "let-go": 3,
  land: 3,
};
const VOLUMES: Record<Noise, number> = {
  raise: 0.08,
  tap: 0.3,
  "grab-palm": 0.45,
  "grab-fingers": 0.5,
  lift: 0.3,
  strain: 0.3,
  slip: 0.35,
  guh: 0.45,
  "let-go": 0.2,
  land: 0.4,
};
/** Each take is played a little higher or lower than recorded, so the same take heard twice is not quite the same. */
const PITCH_SPREAD = 0.06;

/** Plays what the walker makes heard, a take at a time, never the same take twice running. The takes are fetched as
 * the first noise is made, which is in answer to a click, when the browser lets a page make sound. */
export class Sounds {
  private context: AudioContext | null = null;
  private readonly takes = new Map<string, Promise<AudioBuffer | null>>();
  private readonly lastTake = new Map<Noise, number>();

  play(noise: Noise) {
    const context = this.wake();
    if (!context) return;
    const take = this.nextTake(noise);
    void this.takeOf(context, `${noise}-${take}`).then((buffer) => {
      if (!buffer) return;
      const source = context.createBufferSource();
      source.buffer = buffer;
      source.playbackRate.value = 1 + (Math.random() * 2 - 1) * PITCH_SPREAD;
      const gain = context.createGain();
      gain.gain.value = VOLUMES[noise];
      source.connect(gain).connect(context.destination);
      source.start();
    });
  }

  close() {
    void this.context?.close();
    this.context = null;
  }

  private wake(): AudioContext | null {
    if (typeof AudioContext === "undefined") return null;
    this.context ??= new AudioContext();
    if (this.context.state === "suspended") void this.context.resume();
    if (this.takes.size === 0) this.fetchAll(this.context);
    return this.context;
  }

  private fetchAll(context: AudioContext) {
    for (const [noise, count] of Object.entries(TAKES)) {
      for (let take = 1; take <= count; take++) void this.takeOf(context, `${noise}-${take}`);
    }
  }

  private takeOf(context: AudioContext, name: string): Promise<AudioBuffer | null> {
    let take = this.takes.get(name);
    if (!take) {
      take = fetch(`/sounds/${name}.mp3`)
        .then((response) => response.arrayBuffer())
        .then((bytes) => context.decodeAudioData(bytes))
        .catch(() => null);
      this.takes.set(name, take);
    }
    return take;
  }

  private nextTake(noise: Noise): number {
    const count = TAKES[noise];
    const last = this.lastTake.get(noise);
    let take = 1 + Math.floor(Math.random() * count);
    if (count > 1 && take === last) take = (take % count) + 1;
    this.lastTake.set(noise, take);
    return take;
  }
}
