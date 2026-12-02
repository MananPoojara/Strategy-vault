import type {AuthorFile} from '../author-files';

export default {
  order: 2870,
  author: { id: "trongone", name: "Anthony Trongone", tagline: "Stocks & Commodities · trading the middle of the day", books: [
    { id: "trmz", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V24/C12/228TRON.pdf"], title: "Trading In The Middle Zone (Trongone, S&C V.24:12)", year: 2006, blurb: "Trongone · the first 65 minutes' direction and range pick a buy-stop or sell-stop 0.5% from the 10:35 price; out at the end of the middle zone (QQQQ in the article, run on NSE index minutes)" }] },
  identities: ["Anthony Trongone"],
  profile: {
    "kind": "person",
    "mastery": [
      "Intraday trading",
      "Short-term swing"
    ],
    "summary": "Anthony Trongone wrote 'Trading In The Middle Zone' (Technical Analysis of Stocks & Commodities, December 2006), a day-trading method for the Nasdaq-100 ETF that reads the first 65 minutes and trades the rest of the session with stop orders 0.5% from the 10:35 price. This profile rests on the article itself.",
    "known_for": [
      "Trading In The Middle Zone"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "trmz": {"type":"article","people":["Anthony Trongone"]},
  },
} satisfies AuthorFile;
