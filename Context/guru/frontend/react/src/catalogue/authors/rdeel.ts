import type {AuthorFile} from '../author-files';

export default {
  order: 1815,
  author: { id: "rdeel", name: "Robert Deel", tagline: "The Strategic Electronic Day Trader · the open trend run on 5-minute bars", books: [
    { id: "sedt", sourceIds: [], readerPaths: ["#Trash/Heet/Trading Books 1/Robert Deel - The Strategic Electronic Day Trader/Robert Deel - The Strategic Electronic Day Trader.pdf"], title: "The Strategic Electronic Day Trader", year: null, blurb: "Deel · open trend run: higher highs and higher lows from the open above the 7 and 17 EMA, stop at the first bar, out on a 7 EMA violation · run on NIFTY / BANKNIFTY futures and SPY / SPX 5-minute bars as an adaptation of single stocks" }] },
  identities: ["Robert Deel"],
  sourceReview: {
    "sedt": {"type":"book","people":["Robert Deel"]},
  },
} satisfies AuthorFile;
