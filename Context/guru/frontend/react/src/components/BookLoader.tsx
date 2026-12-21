import { LOADER_ART } from "./loader-art";

/** The vault loader: a book whose rules turn into a backtest (artwork in loader-art.ts), with an accessible status. */
export function BookLoader({message = "Loading…"}: {message?: string}) {
  return <div className="bload dz" role="status" aria-live="polite" data-book-loader>
    <div className="vl-wrap" dangerouslySetInnerHTML={{__html: LOADER_ART}} />
    <p>{message}</p>
  </div>;
}
