import type {AuthorFile} from '../author-files';

export default {
  order: 3171,
  author: { id: "jrcherlin", name: "Joe Ross and Mark Cherlin", tagline: "Aktien-Trading (German, four volumes) · the opening breakout", books: [
    { id: "aktorb", sourceIds: [], readerPaths: ["Trading Strategies/Aktien-Trading Band I-IV (Joe Ross, Mark Cherlin)"], title: "Aktien-Trading, Band I-IV", year: null, blurb: "Ross and Cherlin · Band 1 opening breakout: break of the second (or, if it is an inside bar, the first) 5-minute bar, out on the second reversal bar or a breakthrough bar · run on the NIFTY 50 and NIFTYBANK futures and SPY 5-minute bars as a labelled adaptation of the US stock rule; the Ross hook, 1-2-3, ledge and trading-range material is the live Joe Ross card set; the Bollinger Method 2 is jr_bb2" }] },
  identities: ["Joe Ross", "Mark Cherlin"],
  sourceReview: {
    "aktorb": {"type":"book","people":["Joe Ross","Mark Cherlin"]},
  },
} satisfies AuthorFile;
