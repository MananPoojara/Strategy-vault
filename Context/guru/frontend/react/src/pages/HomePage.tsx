import type { ViewSnapshot } from "../state/store";
import { LibraryControls } from "../components/LibraryControls";
import { GuruCard } from "../components/GuruCard";
import { BookCard } from "../components/BookCard";
import { Pagination } from "../components/Pagination";
import { DataCoverageNotice } from "../components/DataCoverageNotice";
import { activeFilters, CLEAR_ALL } from "../services/author-filters";
import "./GurusPage.css";
import { useEffect, useState } from "react";

type ShareCount = { resources_total: number; by_type: [string, number][]; authors: { distinct_author_names: number } };
// User 2 Dec 2026: the Guru page shows four numbers, starting from the research share (data/research-share-count.json,
// the independently verified share-only count). The full breakdown lives in the Research share tab.
function useShareCount() {
  const [d, setD] = useState<ShareCount | null>(null);
  useEffect(() => { let live = true; fetch("data/research-share-count.json", { cache: "no-cache" }).then(r => r.ok ? r.json() : null).then(j => { if (live) setD(j); }).catch(() => {}); return () => { live = false; }; }, []);
  return d;
}
export function HomePage({ snapshot }: { snapshot: ViewSnapshot }) {
  const model = snapshot.home;
  const share = useShareCount();
  const [cols, setColsState] = useState<"3" | "4">(() => { try { return localStorage.getItem("vault-gurus-cols") === "4" ? "4" : "3"; } catch { return "3"; } });
  const setCols = (n: "3" | "4") => { setColsState(n); try { localStorage.setItem("vault-gurus-cols", n); } catch { /* preference only */ } };
  useEffect(() => { document.title = "Gurus · Strategy Vault"; }, []);
  if (!model) return null;
  const books = model.view === "books", active = activeFilters(snapshot.state, model.view);
  const page = model.page, offset = (page.page - 1) * 24, shown = page.shown ?? Math.min(24, page.total - offset), left = page.total - offset - shown;
  return (
    <div className="gp" data-cols={cols}>
      {/* UI 16 Dec 2026: user-confirmed gurus design (home-concepts/gurus.html); counts, filters and cards stay the live ones. */}
      <div className="gp-head">
        <div>
          <h1>Gurus</h1>
          <p className="gp-lede">
            Every author and research house we have read. Open one to see each book, the strategies we took from it, and
            how many are backtested. Backtests appear only where the required data and calculation support are available.
          </p>
          <a className="gp-all" href={model.strategiesLink}>Browse all strategies <span aria-hidden="true">→</span></a>
        </div>
        <dl className="gp-ledger library-summary library-summary-four" data-guru-four>
          {(() => {
            const t = model.counts, ok = !!(t && model.progressCurrent);
            const f = (v: number | undefined) => v !== undefined ? v.toLocaleString("en-US") : "Checking";
            const n = (v: number | undefined) => ok ? f(v) : "Checking";
            const type = (k: string) => share?.by_type.find(([x]) => x === k)?.[1];
            /* 14 Dec 2026 (user): short labels, no definition lines under the tiles. */
            const tiles: [string, string, string, string][] = [
              ["Resources", f(share?.resources_total), share ? `${f(type("Book"))} books · ${f(type("Article"))} articles · ${f(type("Code file"))} code files · ${f(type("Other convertible document"))} other` : "", "shareResources"],
              ["Authors", f(share?.authors.distinct_author_names), "distinct author names", "shareAuthors"],
              ["Strategies coded", n(t?.strategies), `${n(t?.variants)} variants`, "strategies"],
              ["Strategies backtested", n(t?.strategiesBacktested), `${n(t?.variantsWithResult)} variants with a result`, "backtested"],
            ];
            return tiles.map(([label, value, sub, key]) => (
              <div key={key} data-tile={key} className={key === "backtested" ? "hl" : undefined}>
                <dt>{label}</dt>
                <dd data-count={value}>{value}</dd>
                {sub ? <dd className="count-sub">{sub}</dd> : null}
              </div>
            ));
          })()}
        </dl>
      </div>
      {model.counts && model.progressCurrent ? <p className="count-asof gp-asof" data-counts-as-of>Counts as of {model.counts.asOf.text}</p> : null}
      {!model.progressCurrent ? <p className="rnote" role="status">Backtest progress is being checked against the current catalogue. No completion is inferred from enabled code.</p> : null}
      <LibraryControls model={model} state={snapshot.state} chips={false} />
      <DataCoverageNotice issues={model.summaryIssues} />
      {model.resultsPending ? <p className="rnote" role="status" data-results-pending>
        Backtest details for {model.symbol} are still calculating and fill in here when ready. The counts above are already final.
      </p> : null}
      <div id="library-results" aria-live="polite">
        <div className="gp-status library-result-count">
          <h2 className="sr-only">
            {books ? "Books & reading sources" : model.query ? "Search results" : "Authors & collections"}
          </h2>
          <span>
            {books
              ? model.totals && page.total !== model.totals.books
                ? <>Showing <b>{page.total}</b> of {model.totals.books} indexed entries</>
                : <><b>{page.total}</b> indexed entries</>
              : model.listedPeople !== undefined
                ? model.totals && page.total !== model.totals.people + model.totals.collections
                  ? <>Showing <b>{model.listedPeople}</b> of {model.totals.people} authors · {page.total - model.listedPeople} of {model.totals.collections} collections</>
                  : <><b>{model.listedPeople}</b> authors · {page.total - model.listedPeople} collections</>
                : <><b>{page.total}</b> author and collection records</>}
            {model.query ? ` matching “${model.query}”` : ""}
            {active.some((chip) => chip.key !== "library_q") ? " · " + active.filter((chip) => chip.key !== "library_q").map((chip) => chip.label).join(" · ") : ""}
          </span>
          {active.length ? (
            <button type="button" className="gp-clear" onClick={() => window.VaultRuntime.patch({ ...CLEAR_ALL, library_limit: "24", library_page: "1" })}>
              Clear filters
            </button>
          ) : null}
          {!books ? (
            <span className="gp-per">
              Cards per row{" "}
              {(["3", "4"] as const).map((n) => (
                <button type="button" key={n} aria-pressed={cols === n} onClick={() => setCols(n)}>{n}</button>
              ))}
            </span>
          ) : null}
        </div>
        {!books && (snapshot.state.library_sort || "default") === "default" ? <p className="library-backtest-note gp-note">
          Authors with available backtests appear first. Open an author to see all indexed books and their review status.
        </p> : null}
        {page.total ? (
          books ? (
            <div className="library-book-grid">
              {model.bookCards.map((book) => (
                <BookCard key={book.id} book={book} />
              ))}
            </div>
          ) : (
            <div className="gp-grid">
              {model.authorCards.map((author) => (
                <GuruCard key={author.id} author={author} />
              ))}
            </div>
          )
        ) : (
          <div className="empty library-empty">
            <b>No matching books or authors</b>Try another title, author or
            category.
            <button
              className="dbtn sm"
              onClick={() => window.VaultRuntime.patch({ ...CLEAR_ALL, library_page: "1" })}
            >
              Clear search and filters
            </button>
          </div>
        )}
        {left > 0 ? (
          <button type="button" className="gp-load" data-show-more
            onClick={() => window.VaultRuntime.patch({ library_limit: String((page.limit || 24) + 24), library_page: String(page.page) })}>
            Show {Math.min(24, left)} more of {left}
          </button>
        ) : null}
        {page.page > 1 ? <Pagination page={page} /> : null}
      </div>
    </div>
  );
}
