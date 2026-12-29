import { useEffect, useId, useRef, useState } from "react";
import type { Account } from "../services/api";
import { signOut } from "../services/api";
import type { ViewSnapshot } from "../state/store";
import { customPages } from "../app/custom-pages";
import { PALETTES, choosePalette, savedPalette } from "../app/theme";
import "./AppHeader.css";

// The app header (user picked the minimal "m2" option, 16 Dec 2026): wordmark with the nav right after it, account on the far right.

const initials = (name: string) => name.trim().split(/\s+/).filter(Boolean).slice(0, 2).map(w => w[0]!.toUpperCase()).join("") || "?";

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

export function AppHeader({
  account,
  snapshot,
}: {
  account: Account | null;
  snapshot: ViewSnapshot;
}) {
  const [signingOut, setSigningOut] = useState(false),
    [message, setMessage] = useState(""),
    [menu, setMenu] = useState(false),
    [mobile, setMobile] = useState(false),
    [colours, setColours] = useState(false),
    [palette, setPalette] = useState(savedPalette),
    [scrolled, setScrolled] = useState(false);
  const menuBox = useRef<HTMLDivElement>(null), menuButton = useRef<HTMLButtonElement>(null);
  const bar = useRef<HTMLElement>(null), mobileButton = useRef<HTMLButtonElement>(null);
  const colourBox = useRef<HTMLDivElement>(null), colourButton = useRef<HTMLButtonElement>(null);
  const menuId = useId(), mobileId = useId(), colourId = useId();
  usePopover(menu, setMenu, menuBox, menuButton);
  usePopover(mobile, setMobile, bar, mobileButton);
  usePopover(colours, setColours, colourBox, colourButton);
  // The hairline under the bar appears only once the page has scrolled.
  useEffect(() => {
    const on = () => setScrolled(scrollY > 4);
    on(); addEventListener("scroll", on, { passive: true });
    return () => removeEventListener("scroll", on);
  }, []);
  // A route change closes the menus.
  useEffect(() => { const close = () => { setMenu(false); setMobile(false); setColours(false); }; addEventListener("hashchange", close); return () => removeEventListener("hashchange", close); }, []);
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
      <div className="hd-who"><span className="hd-name">{account.user.name}</span><span className="hd-role">{account.user.role}</span></div>
      {account.user.role === "admin" && <a href="/admin.html" className="hd-item">Accounts</a>}
      <button type="button" className="hd-item" disabled={signingOut} onClick={doSignOut}>Sign out</button>
    </>
  );
  return (
    <>
      <header ref={bar} className={`topbar hdr${scrolled ? " hdr-scrolled" : ""}${mobile ? " hdr-open" : ""}`}>
        <div className="hdr-in">
          <a className="wordmark" href="#/" aria-label="Strategy Vault, home">Strategy Vault</a>
          <nav className="topnav" aria-label="Main">{links(true)}</nav>
          {/* Spacer only: the market · instrument · tab line was removed at the user's request (27 Oct 2026). */}
          <div className="status" id="status" aria-hidden="true" />
          <div className="hd-right">
            <div className="hd-pal" ref={colourBox}>
              <button type="button" ref={colourButton} className="hd-pal-btn" aria-haspopup="menu" aria-expanded={colours} aria-controls={colourId}
                aria-label="Site colour" title="Site colour" onClick={() => setColours(!colours)}>
                <span className="hd-sw" style={{ background: PALETTES.find(p => p.id === palette)?.color }} />
              </button>
              <div className="hd-pop" id={colourId} role="menu" aria-label="Site colour" hidden={!colours}>
                {PALETTES.map(p => (
                  <button type="button" role="menuitemradio" aria-checked={p.id === palette} className="hd-item" key={p.id}
                    onClick={() => { setPalette(p.id); choosePalette(p.id); setColours(false); colourButton.current?.focus(); }}>
                    <span className="hd-sw" style={{ background: p.color }} />{p.name}
                  </button>
                ))}
              </div>
            </div>
            {account && (
              <div className="hd-acct" ref={menuBox}>
                <button type="button" ref={menuButton} className="hd-avatar" aria-haspopup="true" aria-expanded={menu} aria-controls={menuId}
                  aria-label={`Account: ${account.user.name}, ${account.user.role}`} title={`${account.user.name} · ${account.user.role}`} onClick={() => setMenu(!menu)}>
                  {initials(account.user.name)}
                </button>
                <div className="hd-pop" id={menuId} hidden={!menu}>{accountItems}</div>
              </div>
            )}
            <button type="button" ref={mobileButton} className="hd-burger" aria-expanded={mobile} aria-controls={mobileId} aria-label={mobile ? "Close menu" : "Open menu"} onClick={() => setMobile(!mobile)}>
              <svg viewBox="0 0 20 20" aria-hidden="true">{mobile ? <path d="M5 5l10 10M15 5 5 15" /> : <path d="M3 7.5h14M3 12.5h14" />}</svg>
            </button>
          </div>
        </div>
        <div className="hd-panel" id={mobileId} hidden={!mobile}>
          <nav aria-label="Main menu">{links(false)}</nav>
          {accountItems && <div className="hd-panel-acct">{accountItems}</div>}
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
