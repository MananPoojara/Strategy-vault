import type {AuthorFile} from '../author-files';

export default {
  order: 3192,
  author: { id: "dcurran", name: "David Curran", tagline: "Forex Avenger · the Bollinger band breakout", books: [
    { id: "fxavbb", sourceIds: [], readerPaths: ["Trading Knowledge I/David Curran - Forex Avenger Trading System (forexavenger.com)/Bonus/5indicators.pdf"], title: "5 Indicators (Forex Avenger Trading System)", year: null, blurb: "Curran \u00b7 a close outside the Bollinger band, a buy stop one pip above that candle, a stop trailing a few pips under the 20-day average (one worked chart, no result table)" }] },
  identities: ["David Curran"],
  sourceReview: {
    "fxavbb": {"type":"book","people":["David Curran"]},
  },
} satisfies AuthorFile;
