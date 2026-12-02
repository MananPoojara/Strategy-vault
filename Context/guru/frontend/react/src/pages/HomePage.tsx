import type { ViewSnapshot } from "../state/store";
import { LibraryControls, LibrarySearch } from "../components/LibraryControls";
import { AuthorCard } from "../components/AuthorCard";
import { BookCard } from "../components/BookCard";
import { Pagination } from "../components/Pagination";
import { DataCoverageNotice } from "../components/DataCoverageNotice";
import { LivingBook } from "../components/LivingBook";
import { CLEAR_ALL } from "../services/author-filters";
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
  if (!model) return null;
  return (
    <>
      <section className="lhero">
        <div className="hero-art" aria-hidden="true">
          <LivingBook />
        </div>
        <h1>Guru's</h1>
        <p className="lede">
          Trading books, their strategy rules, and research on India and US
          markets. Backtests appear only where the required data and calculation
          support are available.
        </p>
        <LibrarySearch query={model.query} authors={model.searchAuthors || []} />
        <div className="hero-cta">
          <a className="dbtn primary" href={model.strategiesLink}>
            Browse all strategies
          </a>
        </div>
      </section>
      <dl className="lstrip library-summary library-summary-four" data-guru-four>
        {(() => {
          const t = model.counts, ok = !!(t && model.progressCurrent);
          const f = (v: number | undefined) => v !== undefined ? v.toLocaleString("en-US") : "Checking";
          const n = (v: number | undefined) => ok ? f(v) : "Checking";
          const type = (k: string) => share?.by_type.find(([x]) => x === k)?.[1];
          const tiles: [string, string, string, string, string][] = [
            ["Resources on the research share", f(share?.resources_total), share ? `${f(type("Book"))} books · ${f(type("Article"))} articles · ${f(type("Code file"))} code files · ${f(type("Other convertible document"))} other` : "", "Every book, article, code file and document on the research share, each counted once (videos and duplicate copies excluded). Breakdown in the Research share tab.", "shareResources"],
            ["Authors on the research share", f(share?.authors.distinct_author_names), "distinct author names", "Distinct author names on the research share. Some names are firms or collections; unnamed items are grouped by source in the Research share tab.", "shareAuthors"],
            ["Strategies coded", n(t?.strategies), `${n(t?.variants)} variants`, "Distinct trading methods coded from the material so far. Variants = every coded setting of those strategies.", "strategies"],
            ["Strategies backtested", n(t?.strategiesBacktested), `${n(t?.variantsWithResult)} variants with a result`, "Strategies with at least one simulated result on the live site.", "backtested"],
          ];
          return tiles.map(([label, value, sub, def, key]) => (
            <div key={key} data-tile={key}>
              <dt>{label}</dt>
              <dd data-count={value}>{value}</dd>
              {sub ? <dd className="count-sub">{sub}</dd> : null}
              <dd className="count-def">{def}</dd>
            </div>
          ));
        })()}
      </dl>
      {model.counts && model.progressCurrent ? <p className="count-asof" data-counts-as-of>Counts as of {model.counts.asOf.text}</p> : null}
      {!model.progressCurrent ? <p className="rnote" role="status">Backtest progress is being checked against the current catalogue. No completion is inferred from enabled code.</p> : null}
      <LibraryControls model={model} state={snapshot.state} />
      <DataCoverageNotice issues={model.summaryIssues} />
      {model.resultsPending ? <p className="rnote" role="status" data-results-pending>
        Backtest details for {model.symbol} are still calculating and fill in here when ready. The counts above are already final.
      </p> : null}
      {model.view === "authors" && (snapshot.state.library_sort || "default") === "default" ? <p className="library-backtest-note">
        Authors with available backtests appear first. Open an author to see all indexed books and their review status.
      </p> : null}
      <div id="library-results" aria-live="polite">
        <div className="library-result-count">
          <h2 className="section-h">
            {model.view === "books"
              ? "Books & reading sources"
              : model.query
                ? "Search results"
                : "Authors & collections"}
          </h2>
          <span>
            {model.view === "books"
              ? model.totals && model.page.total !== model.totals.books
                ? `Showing ${model.page.total} of ${model.totals.books} indexed entries`
                : `${model.page.total} indexed entries`
              : model.listedPeople !== undefined
                ? model.totals && model.page.total !== model.totals.people + model.totals.collections
                  ? `Showing ${model.listedPeople} of ${model.totals.people} authors · ${model.page.total - model.listedPeople} of ${model.totals.collections} collections`
                  : `${model.listedPeople} authors · ${model.page.total - model.listedPeople} collections`
                : `${model.page.total} author and collection records`}
            {model.query ? ` matching “${model.query}”` : ""}
          </span>
        </div>
        {model.page.total ? (
          model.view === "books" ? (
            <div className="library-book-grid">
              {model.bookCards.map((book) => (
                <BookCard key={book.id} book={book} />
              ))}
            </div>
          ) : (
            <div className="gallery">
              {model.authorCards.map((author, index) => (
                <AuthorCard
                  key={author.id}
                  author={author}
                  index={(model.page.page - 1) * 24 + index}
                />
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
        <Pagination page={model.page} />
      </div>
    </>
  );
}
