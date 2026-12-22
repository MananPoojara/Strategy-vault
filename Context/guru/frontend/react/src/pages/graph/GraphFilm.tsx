import { useEffect, useRef, useState } from "react";
import { actAt, chapterAt, credits, fade, type Act } from "../../services/graph/film";
import lines from "../../services/graph/filmLines.json";

// Optional media, produced with scripts/prepare-graph-film.py before building.
export const filmSource = import.meta.glob<string>("./vault-film.mp3", {
  eager: true,
  query: "?url",
  import: "default",
})["./vault-film.mp3"];
export interface Screening {
  audio: HTMLAudioElement;
  act: Act;
  paused: boolean;
}

interface Props {
  film: Screening;
  chapters: { label: string; kind: string }[];
  onAct: (act: Act) => void;
  onPause: (paused: boolean) => void;
  onEnd: (failed?: boolean) => void;
}

function clock(seconds: number) {
  return "0:" + String(Math.floor(seconds)).padStart(2, "0");
}

// Illustrate the high-water mark of a long position. The stop only moves up.
function TrailingStop({ time }: { time: number }) {
  const samples = [92, 84, 88, 63, 71, 51, 41, 54, 39, 25, 34, 20];
  let high = Infinity;
  const stop = samples
    .map((y, i) => {
      high = Math.min(high, y);
      return i ? " H" + i * 20 + " V" + (high + 27) : "M0 " + (high + 27);
    })
    .join("");
  const x = Math.min(220, Math.max(0, (time - 17.12) * 65));
  return (
    <svg
      className="bv-trail"
      viewBox="-6 0 298 135"
      aria-label="Illustration of a trailing stop moving up as price rises"
      style={{ opacity: fade(time, 16.9, 21.98, 0.64) }}
    >
      <clipPath id="bv-trace">
        <rect width={x} height="132" />
      </clipPath>
      <g fill="none" clipPath="url(#bv-trace)" strokeWidth="1.8">
        <polyline stroke="#aff9fa" points={samples.map((y, i) => [20 * i, y].join(",")).join(" ")} />
        <path stroke="#f6c77d" d={stop} />
      </g>
      <g fontSize="11" letterSpacing="1">
        <text x="230" y="24" fill="#aff9fa">
          PRICE
        </text>
        <text x="230" y="51" fill="#f6c77d">
          STOP
        </text>
      </g>
    </svg>
  );
}

export default function GraphFilm({ film, chapters, onAct, onPause, onEnd }: Props) {
  const { audio, paused } = film;
  const [time, setTime] = useState(0);
  const [muted, setMuted] = useState(false);
  const [captions, setCaptions] = useState(false);
  const panel = useRef<HTMLDivElement>(null);
  const callbacks = useRef({ onAct, onPause, onEnd });
  callbacks.current = { onAct, onPause, onEnd };
  useEffect(() => {
    let frame = 0,
      last = -1;
    let act: Act = "opening";
    const draw = () => {
      const t = audio.currentTime;
      if (actAt(t) !== act) {
        act = actAt(t);
        callbacks.current.onAct(act);
      }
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
  const chapter = chapterAt(time, chapters.length);
  const item = chapters[chapter - 1];
  const line = lines.filter(([start]) => time >= Number(start)).length - 1;
  const rule = time >= 37 && time < 39.7 ? "entry" : time >= 39.7 && time < 43.2 ? "exit" : "";
  useEffect(() => {
    if (!rule) return;
    const content = panel.current?.parentElement?.querySelector(".bv-detail-content");
    const row = content?.querySelector<HTMLElement>(`[data-rule="${rule}"]`);
    if (!row || !content) return;
    row.classList.add("bv-lit");
    if (content.scrollHeight > content.clientHeight)
      content.scrollTo({ top: row.offsetTop - content.clientHeight / 3, behavior: "smooth" });
    return () => row.classList.remove("bv-lit");
  }, [rule]);
  const subtitle = lines[line];
  const title = fade(time, 0.45, 5.95, 1.2);
  const closing = fade(time, 49.6, 55.6, 1.45);
  const question = fade(time, 6.3, 12.3, 1.1);
  const dial = time < 10 ? time : time - 49;
  const light = Math.max(0, Math.min(1, (dial - 1.2) / 2.4));
  return (
    <div
      className="bv-film"
      ref={panel}
      tabIndex={-1}
      role="dialog"
      aria-modal="true"
      aria-label="Strategy Vault film"
      data-paused={paused || undefined}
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
      {(title > 0 || closing > 0) && (
        <div className="bv-aperture" style={{ opacity: Math.max(title, closing) }}>
          <svg
            viewBox="-200 -200 400 400"
            aria-hidden="true"
            style={{ transform: "rotate(" + dial * 2 + "deg)" }}
          >
            <circle r="162" />
            <circle r="169" strokeDasharray="1 10.8" />
            <ellipse rx="196" ry="66" transform="rotate(-30)" />
            <circle cx="0" cy="-162" r="3" fill="currentColor" />
            <circle cx="-162" cy="0" r="1.7" fill="white" />
          </svg>
          <div className="bv-marquee" style={{ letterSpacing: 0.09 + 0.012 * dial + "em" }}>
            <small>{closing ? "YOUR NEXT QUESTION" : "WELCOME TO"}</small>
            {closing ? "Where will you go next?" : "STRATEGY VAULT"}
            <i />
            <b
              className="bv-flare"
              aria-hidden="true"
              style={{ left: light * 100 + "%", opacity: Math.sin(Math.PI * light) ** 4 }}
            />
          </div>
        </div>
      )}
      {question > 0 && (
        <div className="bv-question" style={{ opacity: question }}>
          <small>A WINNING TRADE</small>
          <span style={{ opacity: fade(time, 8.85, 12.5, 0.8) }}>When do you get out?</span>
        </div>
      )}
      {time > 16.9 && time < 22 && <TrailingStop time={time} />}
      {item && time < 34.4 && (
        <div className="bv-lower" key={chapter} style={{ opacity: fade(time, 12, 34.4, 0.85) }}>
          <small>
            0{chapter} <i /> {item.kind}
          </small>
          <div>{item.label}</div>
        </div>
      )}

      {(captions || muted) &&
        subtitle &&
        time < Math.min(Number(lines[line + 1]?.[0] ?? 54.2) - 0.12, Number(subtitle[0]) + 4.3) && (
          <div className="bv-subtitle">
            <span>{subtitle[1]}</span>
          </div>
        )}
      <div className="bv-film-info">
        <span>STRATEGY VAULT</span>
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
        <time>{clock(time)} / 0:56</time>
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
