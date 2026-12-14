import type {AuthorFile} from '../author-files';

export default {
  order: 2915,
  author: { id: "rinasystems", name: "RINA Systems (David Stendahl)", tagline: "Money Management Workshop · a moving-average crossover with a Maximum Adverse Excursion stop", books: [
    { id: "rinadm", sourceIds: [], readerPaths: ["USB HDD 1/TradeStation/_Rina (rinafinancial.com)/_Manuals & Articles/Rina Systems Misc Articles/VideoGuide.doc"], title: "Portfolio Analysis and Money Management Workshop Companion Guide", year: null, blurb: "RINA Systems · Deutsche Mark moving-average crossover, long and short sides, $1,500 MAE stop (run on the euro, yen, pound and Swiss franc futures)" }] },
  identities: ["David Stendahl", "RINA Systems"],
  profile: {
    "kind": "person",
    "mastery": [
      "Money management",
      "Trading system evaluation"
    ],
    "summary": "David Stendahl worked at RINA Systems, a TradeStation add-in vendor. This profile rests on the companion guide to the Portfolio Analysis and Money Management workshop only.",
    "known_for": [
      "Portfolio Analysis and Money Management Workshop"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "rinadm": {"type":"course_manual","people":["David Stendahl"]},
  },
} satisfies AuthorFile;
