/** A soft tanpura-like drone made in the browser (Web Audio): four strings tuned Pa · Sa · Sa · low Sa on D, plucked in turn
 *  every ~1.5 s, each a pair of slightly detuned sawtooth voices through a low-pass that closes as the string rings out.
 *  Off by default; start() must follow a click (browsers block sound before one). */
export function createDrone() {
  let ctx: AudioContext | null = null, master: GainNode | null = null, timer = 0;
  const SA = 146.83, STRINGS = [SA * 1.5, SA, SA, SA / 2]; // Pa (A3), Sa (D3), Sa (D3), low Sa (D2)
  const pluck = (f: number, at: number) => {
    if (!ctx || !master) return;
    const g = ctx.createGain(), lp = ctx.createBiquadFilter();
    lp.type = "lowpass"; lp.Q.value = 6;
    lp.frequency.setValueAtTime(f * 14, at); lp.frequency.exponentialRampToValueAtTime(f * 2.2, at + 3.5);
    g.gain.setValueAtTime(0.0001, at); g.gain.exponentialRampToValueAtTime(0.35, at + 0.03); g.gain.exponentialRampToValueAtTime(0.0001, at + 5.5);
    for (const d of [-3, 3]) { const o = ctx.createOscillator(); o.type = "sawtooth"; o.frequency.value = f; o.detune.value = d; o.connect(lp); o.start(at); o.stop(at + 5.6); }
    lp.connect(g); g.connect(master);
  };
  return {
    get on() { return !!ctx; },
    start() {
      if (ctx) return;
      ctx = new AudioContext(); master = ctx.createGain(); master.gain.value = 0.0001; master.connect(ctx.destination);
      master.gain.exponentialRampToValueAtTime(0.06, ctx.currentTime + 1.5);
      let k = 0;
      const step = () => { if (!ctx) return; pluck(STRINGS[k % 4], ctx.currentTime + 0.05); k++; };
      step(); timer = window.setInterval(step, 1500);
    },
    stop() {
      if (!ctx || !master) return;
      const c = ctx; window.clearInterval(timer);
      master.gain.exponentialRampToValueAtTime(0.0001, c.currentTime + 0.8);
      window.setTimeout(() => void c.close(), 900);
      ctx = null; master = null;
    },
  };
}
