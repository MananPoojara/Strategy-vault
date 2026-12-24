import type {AuthorFile} from '../author-files';

export default {
  order: 3351,
  author: { id: "nweintraub", name: "Neal T. Weintraub", tagline: "Trading Chicago Style · the Test-48 breakout system on futures", books: [
    { id: "tchic", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Neal T.Weintraub - Trading Chicago Style/TradingChicagoStyle.pdf"], title: "Trading Chicago Style: Insights and Strategies of Today's Top Traders", year: 1999, blurb: "Weintraub · interviews with Chicago traders; the Test-48 system (48-day breakout, 12-day trailing stop) from the Ch.9 interview, run per market on eight futures; the 4% dip system from Ch.19" }] },
  identities: ["Neal T. Weintraub"],
  profile: {
    "kind": "person",
    "mastery": [
      "Trader interviews"
    ],
    "summary": "Neal T. Weintraub wrote Trading Chicago Style (1999), a book of interviews with Chicago traders. This profile rests on that book only.",
    "known_for": [
      "Trading Chicago Style"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tchic": {"type":"book","people":["Neal T. Weintraub"]},
  },
} satisfies AuthorFile;
