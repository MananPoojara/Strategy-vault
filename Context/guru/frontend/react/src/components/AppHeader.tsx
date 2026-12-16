import { useEffect, useId, useRef, useState } from "react";
import type { Account } from "../services/api";
import { signOut } from "../services/api";
import type { ViewSnapshot } from "../state/store";
import { customPages } from "../app/custom-pages";
import "./AppHeader.css";

/** Header options for the user's comparison (16 Dec 2026, dev preview): ?header=a|b|c, remembered in this browser.
 *  a = home-concepts design bar, b = dark plum bar, c = floating pill. The options not chosen get deleted. */
export type HeaderVariant = "a" | "b" | "c";
const HEADER_KEY = "vault-header";
export function headerVariant(): HeaderVariant {
  const pick = (v: string | null | undefined): HeaderVariant | null => (v === "a" || v === "b" || v === "c" ? v : null);
  let asked: HeaderVariant | null = null;
  try { asked = pick(new URLSearchParams(location.search).get("header")); } catch { /* no URL */ }
  try {
    if (asked) localStorage.setItem(HEADER_KEY, asked);
    return asked || pick(localStorage.getItem(HEADER_KEY)) || "a";
  } catch { return asked || "a"; }
}

const initials = (name: string) => name.trim().split(/\s+/).filter(Boolean).slice(0, 2).map(w => w[0]!.toUpperCase()).join("") || "?";
const Arrow = () => <svg viewBox="0 0 24 24" aria-hidden="true" className="hd-ic"><path d="M5 12h14m-6-6 6 6-6 6" /></svg>;

/** Close a popover on Escape (focus back to its button) and on a click outside it. */
function usePopover(open: boolean, setOpen: (v: boolean) => void, box: React.RefObject<HTMLElement | null>, button: React.RefObject<HTMLButtonElement | null>) {
  useEffect(() => {
    if (!open) return;
    const key = (e: KeyboardEvent) => { if (e.key === "Escape") { setOpen(false); button.current?.focus(); } };
    const click = (e: MouseEvent) => { if (box.current && !box.current.contains(e.target as Node)) setOpen(false); };
    document.addEventListener("keydown", key); document.addEventListener("mousedown", click);
    return () => { document.removeEventListener("keydown", key); document.removeEventListener("mousedown", click); };
  }, [open, setOpen, box, button]);
}

/** Header option b: open the existing All strategies search and put the cursor in it. */
function openStrategySearch() {
  if (!location.hash.startsWith("#/strategies")) location.hash = "#/strategies";
  const started = Date.now();
  const tick = () => { const q = document.getElementById("q") as HTMLInputElement | null; if (q) { q.focus(); q.scrollIntoView?.({ block: "center" }); } else if (Date.now() - started < 8000) setTimeout(tick, 120); };
  tick();
}

export function AppHeader({
  account,
  snapshot,
}: {
  account: Account | null;
  snapshot: ViewSnapshot;
}) {
  const [variant] = useState<HeaderVariant>(headerVariant);
  const [signingOut, setSigningOut] = useState(false),
    [message, setMessage] = useState(""),
    [menu, setMenu] = useState(false),
    [mobile, setMobile] = useState(false),
    [scrolled, setScrolled] = useState(false);
  const menuBox = useRef<HTMLDivElement>(null), menuButton = useRef<HTMLButtonElement>(null);
  const mobileBox = useRef<HTMLDivElement>(null), mobileButton = useRef<HTMLButtonElement>(null);
  const menuId = useId(), mobileId = useId();
  usePopover(menu, setMenu, menuBox, menuButton);
  usePopover(mobile, setMobile, mobileBox, mobileButton);
  useEffect(() => { document.documentElement.dataset.header = variant; }, [variant]);
  useEffect(() => {
    if (variant !== "c") return;
    const on = () => setScrolled(scrollY > 24);
    on(); addEventListener("scroll", on, { passive: true });
    return () => removeEventListener("scroll", on);
  }, [variant]);
  // A route change closes the menus.
  useEffect(() => { const close = () => { setMenu(false); setMobile(false); }; addEventListener("hashchange", close); return () => removeEventListener("hashchange", close); }, []);
  // UI 16 Dec 2026: #/ is the landing page (no tab lit); the library tab is #/gurus.
  const landing = /^#?\/?$/.test(location.hash.split("?")[0]) && !location.hash.includes("?");
  const active = landing ? undefined : snapshot.route?.name;
  const savedCount = window.VaultRuntime?.saved().length || 0;
  const here = (on: boolean) => (on ? { className: "on", "aria-current": "page" as const } : {});
  const links = (primary: boolean) => (
    <>
      <a href="#/gurus" data-r="home" {...here(["home", "author", "reading"].includes(active || ""))}>Gurus</a>
      <a href="#/strategies" data-r="all" {...here(active === "strategies")}>All strategies</a>
      <a href="#/saved" data-r="saved" {...here(active === "saved")}>
        Saved
        <span className="cnt" id={primary ? "saved-count" : undefined} hidden={!savedCount}>{savedCount}</span>
      </a>
      {customPages
        .filter((page) => page.showInNavigation)
        .map((page) => (
          <a href={`#${page.path}`} key={page.path} {...here(location.hash.split("?")[0] === `#${page.path}`)}>{page.label}</a>
        ))}
      <a className="off" aria-disabled="true">YT Strategies<em>soon</em></a>
    </>
  );
  const doSignOut = async () => {
    setSigningOut(true);
    try {
      await signOut();
      location.replace("/login.html");
    } catch {
      setSigningOut(false);
      setMessage("Could not sign out. Please try again.");
    }
  };
  const accountItems = account && (
    <>
      <div className="hd-who"><b>{account.user.name}</b><span>{account.user.role}</span></div>
      {account.user.role === "admin" && <a href="/admin.html" className="hd-item">Accounts</a>}
      <button type="button" className="hd-item" disabled={signingOut} onClick={doSignOut}>Sign out</button>
    </>
  );
  return (
    <>
      <header className={`topbar hdr hdr-${variant}${scrolled ? " hdr-scrolled" : ""}`} data-header={variant}>
        <div className="hdr-in">
          <a className="wordmark" href="#/" aria-label="Strategy Vault, home">
            Strategy<span>Vault</span>
          </a>
          <nav className="topnav" aria-label="Main">{links(true)}</nav>
          {/* Spacer only: the market · instrument · tab line was removed at the user's request (27 Oct 2026). */}
          <div className="status" id="status" aria-hidden="true" />
          <div className="hd-right">
            {variant === "a" && <a className="hd-go" href="#/gurus">Meet the gurus <Arrow /></a>}
            {variant === "b" && (
              <button type="button" className="hd-search" onClick={openStrategySearch} aria-label="Search strategies" title="Search strategies">
                <svg viewBox="0 0 24 24" aria-hidden="true" className="hd-ic"><circle cx="10.5" cy="10.5" r="7" /><path d="m16 16 5 5" /></svg>
              </button>
            )}
            {account && (
              <div className="hd-acct" ref={menuBox}>
                <button type="button" ref={menuButton} className="hd-avatar" aria-haspopup="true" aria-expanded={menu} aria-controls={menuId}
                  aria-label={`Account: ${account.user.name}, ${account.user.role}`} title={`${account.user.name} · ${account.user.role}`} onClick={() => setMenu(!menu)}>
                  {initials(account.user.name)}
                </button>
                <div className="hd-pop" id={menuId} hidden={!menu}>{accountItems}</div>
              </div>
            )}
            <div className="hd-mob" ref={mobileBox}>
              <button type="button" ref={mobileButton} className="hd-burger" aria-expanded={mobile} aria-controls={mobileId} aria-label={mobile ? "Close menu" : "Open menu"} onClick={() => setMobile(!mobile)}>
                <svg viewBox="0 0 24 24" aria-hidden="true" className="hd-ic">{mobile ? <path d="M6 6l12 12M18 6 6 18" /> : <path d="M4 7h16M4 12h16M4 17h16" />}</svg>
              </button>
              <div className="hd-panel" id={mobileId} hidden={!mobile}>
                <nav aria-label="Main menu">{links(false)}</nav>
                {variant === "a" && <a className="hd-go" href="#/gurus">Meet the gurus <Arrow /></a>}
                {variant === "b" && <button type="button" className="hd-item" onClick={() => { setMobile(false); openStrategySearch(); }}>Search strategies</button>}
                {accountItems && <div className="hd-panel-acct">{accountItems}</div>}
              </div>
            </div>
          </div>
        </div>
      </header>
      {message && (
        <div className="account-msg" role="status">
          {message}
          <button onClick={() => setMessage("")} aria-label="Dismiss message">
            ×
          </button>
        </div>
      )}
    </>
  );
}
