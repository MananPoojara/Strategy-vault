import type {AuthorFile} from '../author-files';

export default {
  order: 3108,
  author: { id: "smashingforex", name: "Smashing Forex (smashingforex.com)", tagline: "Smashing Forex System · EMA60 with CCI(14), two lots", books: [
    { id: "smfx", sourceIds: [], readerPaths: ["Trading Knowledge III/Smashing Forex System (smashingforex.com)/Smashing_Forex.pdf"], title: "Smashing Forex System", year: null, blurb: "Smashing System 2 (daily): short on a close below EMA60 with CCI(14) under -100, long on the mirror; two lots, stop at EMA60 or 200 pips, one lot out at +200 pips, the other to break-even with a 200-pip trail (run on the euro and pound futures); System 1 is a 1-hour/4-hour/daily MACD pull-back, not carded" }] },
  identities: ["Smashing Forex"],
  profile: {
    "kind": "organization",
    "mastery": [
      "Foreign exchange",
      "Technical indicators"
    ],
    "summary": "Smashing Forex is a forex trading-system e-book published through smashingforex.com. This profile rests on that e-book only.",
    "known_for": [
      "Smashing Forex System"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "smfx": {"type":"course_manual","people":["Smashing Forex"]},
  },
} satisfies AuthorFile;
