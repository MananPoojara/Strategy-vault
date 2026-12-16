import type {AuthorFile} from '../author-files';

export default {
  order: 2880,
  author: { id: "mqea", name: "MetaTrader expert advisors (research share)", tagline: "MetaTrader 4 expert advisors with complete entry and exit code, run on index bars", books: [
    { id: "mqea", sourceIds: [], readerPaths: ["USB HDD 1/META TRADER/MetaTrader/33 Experts from 2008 MQL Championship/2008.mq4"], title: "MetaTrader expert advisors: 2008.mq4 (RSI levels)", year: 2008, blurb: ".mq4 expert advisors with complete entry and exit code, run on daily index bars: RSI(14) crossing back over 40 / under 60 and always reversing (forex script)" }] },
  identities: ["Sergejs Bogdanovs"],
  profile: {
    "kind": "collection",
    "mastery": [
      "Expert advisors",
      "Swing trading"
    ],
    "summary": "MetaTrader 4 expert advisors from the research share, read from their source code and run on index bars; the first is the 2008 MQL Championship RSI-levels entry by Sergejs Bogdanovs.",
    "known_for": [
      "2008.mq4"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mqea": {"type":"code","people":["Sergejs Bogdanovs"]},
  },
} satisfies AuthorFile;
