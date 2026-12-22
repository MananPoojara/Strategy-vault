import type {AuthorFile} from '../author-files';

export default {
  order: 3108,
  author: { id: "steveburns", name: "Steve Burns", tagline: "How I Made Money Using the Nicolas Darvas System · the Chapter 9 box-breakout rules", books: [
        { id: "bdarv", sourceIds: [], readerPaths: [], title: "How I Made Money Using the Nicolas Darvas System, Which Made Him $2,000,000 in the Stock Market", year: 2011, blurb: "Steve Burns · Darvas box breakout with a buy stop, a box-trailed stop, a 10% maximum stop and a 20% give-back limit (Chapter 9 Rules)" },
        { id: "mabrn", sourceIds: [], readerPaths: ["Manan Pujara/Book-to-rust/Books/Steve Burns/Steve Burns, Holly Burns - Moving Averages 101_ Incredible Signals That Will Make You Money in the Stock Market (2015, Stolly Media, LLC).pdf"], title: "Moving Averages 101: Incredible Signals That Will Make You Money in the Stock Market", year: 2015, blurb: "Steve and Holly Burns · the 10 / 30 day EMA crossover, always in the market (chapter 9, QQQ charts)" },
        { id: "ntrt", sourceIds: [], readerPaths: [], title: "New Trader, Rich Trader: How to Make Money in the Stock Market", year: 2011, blurb: "Steve and Holly Burns · New Trader's 10-day average trend system: buy the trend up through or bounce off the 10-day, 2% stop, 10-day trailing stop, S&P 500 uptrend filter" },
  ], },
  identities: ["Steve Burns"],
  profile: {
    "kind": "person",
    "mastery": [
      "Stock trading",
      "Trend following"
    ],
    "summary": "Steve Burns writes on rule-based stock trading, including a modern summary of the Darvas box method. This profile rests on this one book only.",
    "known_for": [
      "How I Made Money Using the Nicolas Darvas System"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bdarv": {"type":"book","people":[]},
    "mabrn": {"type":"book","people":["Steve Burns"]},
    "ntrt": {"type":"book","people":["Steve Burns"]},
  },
} satisfies AuthorFile;
