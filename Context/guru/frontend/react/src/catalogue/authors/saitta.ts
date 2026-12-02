import type {AuthorFile} from '../author-files';

export default {
  order: 2880,
  author: { id: "saitta", name: "Alex Saitta", tagline: "Stocks & Commodities · a price- and volume-based system", books: [
    { id: "saitpv", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V14/C03/TRADERS.pdf"], title: "A price- and volume-based system (Saitta, S&C V.14:3; Traders' Tips code)", year: 1996, blurb: "Saitta · stop and reverse on the 20-day average of the close, entries confirmed by above-average volume (the Traders' Tips page prints the TradeStation code)" }] },
  identities: ["Alex Saitta"],
  profile: {
    "kind": "person",
    "mastery": [
      "Moving averages",
      "System design & testing"
    ],
    "summary": "Alex Saitta wrote 'A price- and volume-based system' (Technical Analysis of Stocks & Commodities, March 1996), a moving-average cross system on the 20-day average of the close that adds a volume confirmation. This profile rests on the Traders' Tips page that prints its code.",
    "known_for": [
      "A price- and volume-based system"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "saitpv": {"type":"article","people":["Alex Saitta"]},
  },
} satisfies AuthorFile;
