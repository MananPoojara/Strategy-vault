import { useEffect, useRef, useState } from "react";

// Scott Buckley, CC BY 4.0. The last eight seconds overlap the intro so the
// track can repeat without a silent gap. Keep the attribution with the player.
// Run scripts/prepare-graph-score.sh to supply the optional audio asset.
const score = import.meta.glob<string>("./adrift.mp3", { eager: true, query: "?url", import: "default" })["./adrift.mp3"];

function createPlayer() {
  const context = new AudioContext();
  const track = new Audio(score);
  track.loop = true;
  const level = context.createGain();
  level.gain.value = 0;
  context.createMediaElementSource(track).connect(level).connect(context.destination);
  return { context, track, level };
}

// A brief filtered rush of air, routed through the same mute and reading gain.
function enterCluster({ context, level }: ReturnType<typeof createPlayer>) {
  const buffer = context.createBuffer(1, context.sampleRate * 2, context.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < data.length; i++) data[i] = 2 * Math.random() - 1;
  const air = context.createBufferSource();
  air.buffer = buffer;
  const tone = context.createBiquadFilter();
  tone.type = "bandpass";
  const now = context.currentTime;
  tone.frequency.setValueAtTime(160, now);
  tone.frequency.exponentialRampToValueAtTime(780, now + 1.15);
  tone.frequency.exponentialRampToValueAtTime(140, now + 2);
  const envelope = context.createGain();
  envelope.gain.setValueAtTime(0, now);
  envelope.gain.linearRampToValueAtTime(0.04, now + 1.15);
  envelope.gain.linearRampToValueAtTime(0, now + 2);
  air.connect(tone).connect(envelope).connect(level);
  air.start(now);
}

export function GraphSound({ depth, reading, space, suspended }: { suspended: boolean; depth: number; reading: boolean; space: boolean }) {
  const player = useRef<ReturnType<typeof createPlayer> | null>(null);
  const previous = useRef(depth);
  const [enabled, setEnabled] = useState(false);
  const [failed, setFailed] = useState(false);
  const attempt = useRef(0);

  useEffect(() => () => {
    attempt.current++;
    const current = player.current;
    if (!current) return;
    current.track.pause();
    current.track.removeAttribute("src");
    current.track.load();
    void current.context.close();
    player.current = null;
  }, []);

  useEffect(() => {
    const current = player.current;
    if (!current) return;
    const { level, context, track } = current;
    const volume = enabled && !suspended ? (reading ? 0.42 : 0.84) : 0;
    level.gain.setTargetAtTime(volume, context.currentTime, enabled ? 0.38 : 0.045);
    if (!enabled || suspended) {
      const timer = window.setTimeout(() => track.pause(), 250);
      return () => window.clearTimeout(timer);
    }
    if (track.paused) void track.play().catch(() => setEnabled(false));
  }, [enabled, reading, suspended]);

  useEffect(() => {
    if (enabled && space && !reading && depth > previous.current && player.current)
      enterCluster(player.current);
    previous.current = depth;
  }, [depth, enabled, reading, space]);

  async function toggle() {
    const id = ++attempt.current;
    setEnabled(!enabled);
    if (enabled) return;
    try {
      const { context, track } = (player.current ??= createPlayer());
      if (failed) track.load();
      setFailed(false);
      await Promise.all([context.resume(), track.play()]);
    } catch {
      if (id === attempt.current) {
        setEnabled(false);
        setFailed(true);
      }
    }
  }

  if (!score) return null;
  return (
    <div className="bv-sound">
      <button
        type="button"
        aria-label="Graph sound"
        aria-pressed={enabled}
        aria-describedby="bv-music-credit"
        onClick={toggle}
      >
        <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor"
          strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
          <path d="M3 9h4l5-4v14l-5-4H3z" />
          <path d={enabled ? "M16 8q4 4 0 8M19 5q7 7 0 14" : "m16 9 6 6m0-6-6 6"} />
        </svg>
        {failed && <span role="status">Retry</span>}
      </button>
      <div id="bv-music-credit">
        <strong>{failed ? "Audio unavailable" : enabled ? "Mute sound" : "Enable sound"}</strong>
        <a href="https://www.scottbuckley.com.au/library/adrift-among-infinite-stars/" target="_blank" rel="noreferrer">
          Adrift Among Infinite Stars
        </a>
        by Scott Buckley · <a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noreferrer">CC BY 4.0</a>
        <small>Looped and volume adjusted</small>
      </div>
    </div>
  );
}
