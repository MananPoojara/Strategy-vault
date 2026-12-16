import { useState } from "react";
import type { Account } from "../services/api";
import { signOut } from "../services/api";
import type { ViewSnapshot } from "../state/store";
import { customPages } from "../app/custom-pages";
export function AppHeader({
  account,
  snapshot,
}: {
  account: Account | null;
  snapshot: ViewSnapshot;
}) {
  const [signingOut, setSigningOut] = useState(false),
    [message, setMessage] = useState("");
  // UI 16 Dec 2026: #/ is the landing page (no tab lit); the library tab is #/gurus.
  const landing = /^#?\/?$/.test(location.hash.split("?")[0]) && !location.hash.includes("?");
  const active = landing ? undefined : snapshot.route?.name;
  const savedCount = window.VaultRuntime?.saved().length || 0;
  return (
    <>
      <header className="topbar">
        <a className="wordmark" href="#/">
          STRATEGY VAULT
        </a>
        <nav className="topnav">
          <a
            href="#/gurus"
            data-r="home"
            className={
              ["home", "author", "reading"].includes(active || "") ? "on" : ""
            }
          >
            Gurus
          </a>
          <a
            href="#/strategies"
            data-r="all"
            className={active === "strategies" ? "on" : ""}
          >
            All strategies
          </a>
          <a
            href="#/saved"
            data-r="saved"
            className={active === "saved" ? "on" : ""}
          >
            Saved
            <span className="cnt" id="saved-count" hidden={!savedCount}>
              {savedCount}
            </span>
          </a>
          {customPages
            .filter((page) => page.showInNavigation)
            .map((page) => (
              <a href={`#${page.path}`} key={page.path} className={location.hash.split("?")[0] === `#${page.path}` ? "on" : ""}>
                {page.label}
              </a>
            ))}
          <a className="off">
            YT Strategies<em>soon</em>
          </a>
        </nav>
        {/* Spacer only: the market · instrument · tab line was removed at the user's request (27 Oct 2026). */}
        <div className="status" id="status" aria-hidden="true" />
        {/* User 16 Dec 2026: the colour theme picker is removed; the app uses one theme (src/app/theme.ts). */}
        {account && (
          <div className="account-tools">
            <span className="account-name">
              {account.user.name} · {account.user.role}
            </span>
            {account.user.role === "admin" && (
              <a href="/admin.html">Accounts</a>
            )}
            <button
              type="button"
              disabled={signingOut}
              onClick={async () => {
                setSigningOut(true);
                try {
                  await signOut();
                  location.replace("/login.html");
                } catch {
                  setSigningOut(false);
                  setMessage("Could not sign out. Please try again.");
                }
              }}
            >
              Sign out
            </button>
          </div>
        )}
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
