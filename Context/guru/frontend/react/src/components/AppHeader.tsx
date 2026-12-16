import { useEffect, useId, useRef, useState } from "react";
import type { Account } from "../services/api";
import { signOut } from "../services/api";
import type { ViewSnapshot } from "../state/store";
import { customPages } from "../app/custom-pages";
import "./AppHeader.css";

/** Minimal header options for the user's comparison (16 Dec 2026, dev preview): ?header=m1|m2, remembered in this
 *  browser, default m1. m1 = nav centred; m2 = nav right after the wordmark. The option not chosen gets deleted. */
export type HeaderVariant = "m1" | "m2";
const HEADER_KEY = "vault-header";
export function headerVariant(): HeaderVariant {
  const pick = (v: string | null | undefined): HeaderVariant | null => (v === "m1" || v === "m2" ? v : null);
  let asked: HeaderVariant | null = null;
  try { asked = pick(new URLSearchParams(location.search).get("header")); } catch { /* no URL */ }
  try {
    if (asked) localStorage.setItem(HEADER_KEY, asked);
    return asked || pick(localStorage.getItem(HEADER_KEY)) || "m1";
  } catch { return asked || "m1"; }
}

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
  const [variant] = useState<HeaderVariant>(headerVariant);
  const [signingOut, setSigningOut] = useState(false),
    [message, setMessage] = useState(""),
    [menu, setMenu] = useState(false),
    [mobile, setMobile] = useState(false),
    [scrolled, setScrolled] = useState(false);
  const menuBox = useRef<HTMLDivElement>(null), menuButton = useRef<HTMLButtonElement>(null);
  const bar = useRef<HTMLElement>(null), mobileButton = useRef<HTMLButtonElement>(null);
  const menuId = useId(), mobileId = useId();
  usePopover(menu, setMenu, menuBox, menuButton);
  usePopover(mobile, setMobile, bar, mobileButton);
  useEffect(() => { document.documentElement.dataset.header = variant; }, [variant]);
  // The hairline under the bar appears only once the page has scrolled.
  useEffect(() => {
    const on = () => setScrolled(scrollY > 4);
    on(); addEventListener("scroll", on, { passive: true });
    return () => removeEventListener("scroll", on);
  }, []);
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
      <div className="hd-who"><span className="hd-name">{account.user.name}</span><span className="hd-role">{account.user.role}</span></div>
      {account.user.role === "admin" && <a href="/admin.html" className="hd-item">Accounts</a>}
      <button type="button" className="hd-item" disabled={signingOut} onClick={doSignOut}>Sign out</button>
    </>
  );
  return (
    <>
      <header ref={bar} className={`topbar hdr hdr-${variant}${scrolled ? " hdr-scrolled" : ""}${mobile ? " hdr-open" : ""}`} data-header={variant}>
        <div className="hdr-in">
          <a className="wordmark" href="#/" aria-label="Strategy Vault, home">Strategy Vault</a>
          <nav className="topnav" aria-label="Main">{links(true)}</nav>
          {/* Spacer only: the market · instrument · tab line was removed at the user's request (27 Oct 2026). */}
          <div className="status" id="status" aria-hidden="true" />
          <div className="hd-right">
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
