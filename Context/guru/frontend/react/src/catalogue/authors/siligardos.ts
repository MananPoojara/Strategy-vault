import type {AuthorFile} from '../author-files';

export default {
  order: 2900,
  author: { id: "siligardos", name: "Giorgos Siligardos", tagline: "Stocks & Commodities · the Leader of the MACD", books: [
    { id: "sileader", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V26/C07"], title: "Leader Of The MACD (Siligardos, S&C V.26:7; Traders' Tips systems)", year: 2008, blurb: "Siligardos · the MACD Leader (a leading MACD built from the EMAs of the close's distance to its EMAs) crossing the MACD line: stop and reverse (the Traders' Tips pages print the NeoTicker system and the function)" }] },
  identities: ["Giorgos Siligardos"],
  profile: {
    "kind": "person",
    "mastery": [
      "Indicators",
      "MACD"
    ],
    "summary": "Giorgos Siligardos wrote 'Leader Of The MACD' (Technical Analysis of Stocks & Commodities, July 2008), a leading version of the MACD. This profile rests on the Traders' Tips pages of that issue that print the indicator and a crossing system.",
    "known_for": [
      "Leader Of The MACD"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "sileader": {"type":"article","people":["Giorgos Siligardos"]},
  },
} satisfies AuthorFile;
