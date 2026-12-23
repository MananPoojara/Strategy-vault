import { useEffect, useRef, useState } from "react";
import { credits, fade, cutTimes, portraits, type Archive } from "../../services/graph/film";
import lines from "../../services/graph/filmLines.json";

// Optional media, produced with scripts/prepare-graph-film.py before building.
export const filmSource = import.meta.glob<string>("./vault-film.mp3", {
  eager: true,
  query: "?url",
  import: "default",
})["./vault-film.mp3"];
export interface Screening {
  audio: HTMLAudioElement;
  archive: Archive;
  paused: boolean;
}

interface Props {
  film: Screening;
  onPause: (paused: boolean) => void;
  onEnd: (failed?: boolean) => void;
}

function clock(seconds: number) {
  return Math.floor(seconds / 60) + ":" + String(Math.floor(seconds) % 60).padStart(2, "0");
}

function Titles({ time: t, archive: a }: { time: number; archive: Archive }) {
  const number = (n: number) => n.toLocaleString("en-US");
  const i = portraits.filter((start) => start <= t).length - 1;
  const book = a.cast[i];
  const matte = Math.max(
    1 - ease(t / 1.15),
    ease((t - 67) / 2),
    ...cutTimes.map((c) => 0.9 * (1 - ease(Math.abs(t - c) / 0.36))),
  );
  function ease(v: number) {
    const x = Math.max(0, Math.min(1, v));
    return x * x * (3 - 2 * x);
  }
  return (
    <>
      {t >= 9.4 && t < 16 && (
        <div className="bv-stat center" style={{ opacity: fade(t, 9.4, 16, 1.05) }}>
          <b>{number(a.catalogue)}</b>
          <small>Books in the research catalogue</small>
        </div>
      )}
      {t >= 16 && t < 32.6 && (
        <>
          <div className="bv-tags" style={{ opacity: fade(t, 19.2, 27.1, 1.1) }}>
            {[
              "Jeff Cooper",
              "Dave Landry",
              "Larry Williams",
              "Alexander Elder",
              "Larry Connors",
              "Perry Kaufman",
              "Jake Bernstein",
            ].map((name) => {
              const j = a.profiles.findIndex((p) => p.name === name);
              return j < 0 ? null : (
                <span key={name} className="bv-signature" data-index={j}>
                  {name}
                </span>
              );
            })}
          </div>
          <div className="bv-ledger" style={{ opacity: fade(t, 16.4, 32.6, 0.95) }}>
            <small>Mapped in the book graph</small>
            <div key={t < 26.55 ? "source" : "work"}>
              {t < 26.55 ? (
                <>
                  <b>{number(a.profiles.length)}</b> author profiles <b>{number(a.books)}</b> books
                </>
              ) : (
                <>
                  <b>{number(a.strategies)}</b> strategies <b>{number(a.variants)}</b> variants
                </>
              )}
            </div>
          </div>
        </>
      )}
      {book && t < 46.6 && (
        <div
          className={"bv-byline " + (i === 1 ? "right" : "")}
          style={{ opacity: fade(t, portraits[i], portraits[i] + 4.6, 0.65) }}
        >
          <small>{["Momentum", "Swing trading", "Price patterns"][i]}</small>
          <strong>{book.name}</strong>
          <em>{book.title}</em>
        </div>
      )}
      {t >= 52 && t < 61.8 && (
        <div className="bv-stat finding" style={{ opacity: fade(t, 52, 61.8, 1.0) }}>
          <small>One shared idea</small>
          <strong>Time exits</strong>
          <div>
            {a.connected.length} books <i /> {a.linked} author profiles
          </div>
        </div>
      )}
      {t >= 61.8 && (
        <div
          className="bv-finale"
          style={{ opacity: fade(t, 62.2, 68.85, 1.4), letterSpacing: 0.09 + 0.012 * (t - 62) + "em" }}
        >
          Strategy Vault
        </div>
      )}
      <div className="bv-matte" style={{ opacity: matte }} />
    </>
  );
}

export default function GraphFilm({ film, onPause, onEnd }: Props) {
  const { audio, paused } = film;
  const [awake, setAwake] = useState(true);
  const touched = useRef(performance.now());
  const [time, setTime] = useState(0);
  const [muted, setMuted] = useState(false);
  const [captions, setCaptions] = useState(false);
  const panel = useRef<HTMLDivElement>(null);
  const callbacks = useRef({ onPause, onEnd });
  callbacks.current = { onPause, onEnd };
  useEffect(() => {
    let frame = 0,
      last = -1;

    const draw = () => {
      const t = audio.currentTime;
      setAwake(audio.paused || performance.now() - touched.current < 2600);
      if (Math.abs(t - last) >= 1 / 30) {
        setTime(t);
        last = t;
      }
      frame = requestAnimationFrame(draw);
    };
    const visibility = () => {
      if (document.hidden) audio.pause();
    };
    audio.onpause = () => callbacks.current.onPause(true);
    audio.onplaying = () => callbacks.current.onPause(false);
    audio.onended = () => callbacks.current.onEnd();
    audio.onerror = () => callbacks.current.onEnd(true);
    document.addEventListener("visibilitychange", visibility);
    panel.current?.focus({ preventScroll: true });
    draw();
    return () => {
      cancelAnimationFrame(frame);
      document.removeEventListener("visibilitychange", visibility);
      audio.onplaying = audio.onpause = audio.onended = audio.onerror = null;
      audio.pause();
    };
  }, [audio]);

  function toggle() {
    if (audio.paused) void audio.play().catch(() => onEnd(true));
    else audio.pause();
  }
  const line = lines.filter(([start]) => time >= Number(start)).length - 1;
  const subtitle = lines[line];
  return (
    <div
      className="bv-film"
      ref={panel}
      tabIndex={-1}
      role="dialog"
      aria-modal="true"
      aria-label="Strategy Vault film"
      data-paused={paused || undefined}
      data-awake={awake || undefined}
      onPointerMove={() => {
        touched.current = performance.now();
      }}
      onPointerDown={() => {
        touched.current = performance.now();
      }}
      onFocus={() => {
        touched.current = performance.now();
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          onEnd();
        }
        if (e.code === "Space" && e.target === e.currentTarget) {
          e.preventDefault();
          toggle();
        }
        if (e.key === "Tab") {
          const buttons = panel.current!.querySelectorAll<HTMLElement>("button, a");
          if (e.shiftKey && (e.target === buttons[0] || e.target === panel.current)) {
            e.preventDefault();
            buttons[buttons.length - 1]?.focus();
          } else if (!e.shiftKey && e.target === buttons[buttons.length - 1]) {
            e.preventDefault();
            buttons[0]?.focus();
          }
        }
      }}
    >
      <Titles time={time} archive={film.archive} />
      {(captions || muted) &&
        subtitle &&
        time < Math.min(Number(lines[line + 1]?.[0] ?? 67) - 0.12, Number(subtitle[0]) + 6.55) && (
          <div className="bv-subtitle">
            <span>{subtitle[1]}</span>
          </div>
        )}
      <div className="bv-film-info" data-credits={time > 61.8 || undefined}>
        <span>THE BOOK COLLECTION</span>
        <span>
          Voice · Kokoro　 Music ·{" "}
          <a
            href="https://www.scottbuckley.com.au/library/adrift-among-infinite-stars/"
            target="_blank"
            rel="noreferrer"
          >
            Adrift Among Infinite Stars
          </a>{" "}
          by Scott Buckley ·{" "}
          <a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noreferrer">
            CC BY 4.0
          </a>{" "}
          · edited
        </span>
      </div>
      <div className="bv-transport">
        <progress max={credits} value={time} aria-label="Film progress" />
        <button onClick={toggle}>{paused ? "▶ Resume" : "Ⅱ Pause"}</button>
        <time>{clock(time)} / 1:09</time>
        <button
          aria-label="Closed captions"
          aria-pressed={captions || muted}
          disabled={muted}
          onClick={() => setCaptions(!captions)}
        >
          CC
        </button>
        <button onClick={() => setMuted((audio.muted = !muted))}>{muted ? "Unmute" : "Mute"}</button>
        <button onClick={() => onEnd()}>Exit film</button>
      </div>
    </div>
  );
}
