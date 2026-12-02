import type { ViewSnapshot } from "../state/store";
import { LibraryControls, LibrarySearch } from "../components/LibraryControls";
import { AuthorCard } from "../components/AuthorCard";
import { BookCard } from "../components/BookCard";
import { Pagination } from "../components/Pagination";
import { DataCoverageNotice } from "../components/DataCoverageNotice";
import { LivingBook } from "../components/LivingBook";
import { CLEAR_ALL } from "../services/author-filters";
export function HomePage({ snapshot }: { snapshot: ViewSnapshot }) {
  const model = snapshot.home;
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
      <dl className="lstrip library-summary library-summary-strategies">
        {(() => {
          const t = model.counts, ok = !!(t && model.progressCurrent);
          const n = (v: number | undefined) => ok && v !== undefined ? v.toLocaleString("en-US") : "Checking";
          const tiles: [string, string, string, string, string][] = [
            ["Strategies", n(t?.strategies), `${n(t?.strategiesBacktested)} backtested`, "Distinct trading methods from the books. Backtested = at least one simulated result on the live site (published result).", "strategies"],
            ["Variants", n(t?.variants), `${n(t?.variantsWithResult)} with a result`, "Every coded setting/version of those strategies. With a result = at least one simulated result on the live site (published result).", "variants"],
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
      <dl className="lstrip library-summary library-summary-catalogue" data-catalogue>
        {(() => {
          const c = model.counts?.catalogue, ok = !!(c && model.progressCurrent);
          const n = (v: number | undefined) => ok && v !== undefined ? v.toLocaleString("en-US") : "Checking";
          const tiles: [string, string, string, string][] = [
            ["Book entries", n(c?.bookEntries), "Every book entry on the site catalogue.", "bookEntries"],
            ["Books with coded strategies", n(c?.booksCoded), "Book entries with at least one registered variant.", "booksCoded"],
            ["Books with a backtested strategy", n(c?.booksBacktested), "Book entries with at least one backtested strategy.", "booksBacktested"],
            ["Author profiles", n(c?.profiles), "Profiles on the site: people plus firms and collections, not a count of people.", "profiles"],
            ["Profiles with a backtested book", n(c?.profilesBacktested), "Author profiles with at least one book counted in the tile “Books with a backtested strategy”.", "profilesBacktested"],
          ];
          return tiles.map(([label, value, def, key]) => (
            <div key={key} data-tile={key}><dt>{label}</dt><dd data-count={value}>{value}</dd><dd className="count-def">{def}</dd></div>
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
