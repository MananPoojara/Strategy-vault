import type {AuthorFile} from '../author-files';

export default {
  order: 2907,
  author: { id: "ccurran", name: "Chris Curran", tagline: "3-Line Break day trading · a one-minute E-mini method", books: [
    { id: "currn", sourceIds: [], readerPaths: ["Trading Knowledge II/@TradingMarkets.com & TradersLibrary.com/Chris Curran - Trading The Curran 3-Line Break Method A Professional Strategy For Daytrading The Eminis/Curran/text/maindoc.htm"], title: "Trading the Curran 3-Line Break Method (TradingMarkets course)", year: 2003, blurb: "Curran · one-minute 3-Line Break day system: limit entry just beyond a broken Break Price, stop at the new Break Price or 2 points, flat at the close (run on NSE indices)" }] },
  identities: ["Chris Curran"],
  profile: {
    "kind": "person",
    "mastery": [
      "Day trading",
      "E-mini futures"
    ],
    "summary": "Chris Curran presents a one-minute 3-Line Break day-trading method for the E-mini S&P 500 in a TradingMarkets course module. This profile rests on that module only.",
    "known_for": [
      "The Curran 3-Line Break Method"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "currn": {"type":"course_manual","people":["Chris Curran"]},
  },
} satisfies AuthorFile;
