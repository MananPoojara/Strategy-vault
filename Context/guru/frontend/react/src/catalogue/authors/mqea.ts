import type {AuthorFile} from '../author-files';

export default {
  order: 2880,
  author: { id: "mqea", name: "MetaTrader expert advisors (research share)", tagline: "MetaTrader 4 expert advisors with complete entry and exit code, run on index bars", books: [
    { id: "mqea", sourceIds: [], readerPaths: ["USB HDD 1/META TRADER/MetaTrader/33 Experts from 2008 MQL Championship/2008.mq4", "USB HDD 1/META TRADER/MetaTrader/Eas Pack Unlocked (pro-fx-experts.com)/EA8-IMA-Expert.mq4"], title: "MetaTrader expert advisors: 2008.mq4 (RSI levels) and IMA-Expert (shifted moving average)", year: 2008, blurb: "Two .mq4 expert advisors with complete entry and exit code: RSI(14) crossing back over 40 / under 60 and always reversing; a bar crossing the 12-bar SMA shifted 6 bars, closed by the opposite cross (forex scripts, run on daily index bars)" }] },
  identities: ["Sergejs Bogdanovs", "Pro FX Experts"],
  profile: {
    "kind": "collection",
    "mastery": [
      "Expert advisors",
      "Swing trading"
    ],
    "summary": "Two MetaTrader 4 expert advisors from the research share, read from their source code: the 2008 MQL Championship RSI-levels entry by Sergejs Bogdanovs and the Pro FX Experts IMA-Expert, the standard MetaTrader moving-average sample.",
    "known_for": [
      "2008.mq4",
      "IMA-Expert"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mqea": {"type":"code","people":["Sergejs Bogdanovs","Pro FX Experts"]},
  },
} satisfies AuthorFile;
