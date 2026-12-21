import type { BookCard as Model } from "../state/store";
import { hash, TONES } from "./GuruCard";
const labels: Record<string, string> = {
  "rule-based": "Rule-based",
  psychology: "Psychology",
  "money-management": "Money management",
};
// UI 21 Dec 2026 (user: "like Kindle or a good book site"): the cover is the tile. The official cover when the app
// holds one (data/covers), else a typographic cover in the author name plate's tones: never a made-up picture.
function MadeCover({ book }: { book: Model }) {
  const [tint, acc] = TONES[hash(book.title || book.id) % TONES.length], title = book.title || "Title not recorded";
  const size = title.length > 60 ? "xs" : title.length > 32 ? "s" : "";
  return (
    <span className="lb-made" style={{ "--tint": tint, "--acc": acc } as React.CSSProperties}>
      <small>{book.author}</small>
      <i />
      <b className={size || undefined}>{title}</b>
      <span className="yr">{/^\d{4}$/.test(book.year) ? book.year : ""}</span>
    </span>
  );
}
export function BookCard({ book }: { book: Model }) {
  const kind = book.kind === "catalogue" ? "Catalogue book entry" : "Reading source · identity review";
  return (
    <article className="library-book lb" data-library-book={book.id}>
      {/* The title link below is the keyboard stop; the cover is the same link for the pointer. */}
      <a className="lb-cover" href={book.href} tabIndex={-1} aria-hidden="true">
        {book.cover ? <img src={book.cover} alt="" loading="lazy" /> : <MadeCover book={book} />}
      </a>
      <div className="lb-body">
        <div className="lb-meta">
          <span className={`book-progress progress-${book.progressStatus || "in_progress"}`} title={book.progressReason}>{book.progressLabel || "In progress"}</span>
          <span className="lb-year" title={book.year}>{book.year}</span>
        </div>
        <h3>
          <a href={book.href} title={book.title}>{book.title || "Title not recorded"}</a>
        </h3>
        <p className="library-book-author" title={book.author}>{book.author}</p>
        {book.scope === "technical" ? <div className="book-types"><span>Supporting technical reference</span></div> : book.scope === "pending" ? <p className="category-pending">Market relevance review pending</p> : book.categories.length ? (
          <div className="book-types">
            {book.categories.map((category) => (
              <span
                key={category}
                title="Topic classification; independent backtest verification is separate"
              >
                {labels[category] || category}
              </span>
            ))}
          </div>
        ) : (
          <p className="category-pending">Topic review pending</p>
        )}
        <p className="book-progress-reason" title={book.progressReason}>{book.progressReason}</p>
        <p className="library-book-summary" title={book.summary}>{book.summary}</p>
        <div className="library-book-foot">
          <span className="library-book-kind">{kind}</span>
          <a href={book.href}>
            {book.live && book.categories.includes("rule-based")
              ? "Open book & rules"
              : "Open reading page"}{" "}
            <span aria-hidden="true">↗</span>
          </a>
        </div>
      </div>
    </article>
  );
}
