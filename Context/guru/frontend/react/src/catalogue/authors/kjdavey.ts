import type {AuthorFile} from '../author-files';

export default {
  order: 2051,
  author: { id: "kjdavey", name: "Kevin J. Davey", tagline: "Entry and Exit Confessions of a Champion Trader · Entry #1, the metals reversal, runs here on gold and silver futures", books: [
    { id: "dvent", sourceIds: [], title: "Entry and Exit Confessions of a Champion Trader", year: null, blurb: "Davey · reverse on a close against the last close once an open loss passes US$1,000 per contract (printed TradeStation code)" },
    { id: "dbwat", sourceIds: [], readerPaths: ["Harsh Mone/General/Learnings (Duplicate Files)/Building Winning Algorithmic Trading Systems_ A Trader's Journey from Data Mining to Monte Carlo Simulation to Live Trading ( PDFDrive ).pdf"], title: "Building Winning Algorithmic Trading Systems", year: 2014, blurb: "Davey · Appendix A baseline: two lower closes buy and two higher closes sell short, stop and reverse, ATR stop; run on Euro FX futures" },
  ]},
  identities: ["Kevin Davey", "Kevin J. Davey"],
  profile: {
    "kind": "person",
    "mastery": [
      "Futures systems",
      "Strategy development"
    ],
    "summary": "Kevin J. Davey wrote Entry and Exit Confessions of a Champion Trader, a catalogue of 52 entries and exits with TradeStation code. This profile covers the Entry #1 metals reversal.",
    "known_for": [
      "Entry and Exit Confessions of a Champion Trader"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dvent": {"type":"book","people":["Kevin J. Davey"]},
    "dbwat": {"type":"book","people":["Kevin J. Davey"]},
  },
} satisfies AuthorFile;
