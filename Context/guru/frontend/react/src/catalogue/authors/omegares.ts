import type {AuthorFile} from '../author-files';

export default {
  order: 2905,
  author: { id: "omegares", name: "Gaston Sanchez", tagline: "Omega Research · Traders' Tips systems in EasyLanguage", books: [
    { id: "trixsc", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V15/C08"], title: "TRIX System S&C (Sanchez and Rivera, S&C V.15:8 Traders' Tips)", year: 1997, blurb: "Omega Research · a TRIX system in EasyLanguage: long when the triple-smoothed log-price change crosses above zero or above its 8-bar regression average, short when it crosses below either (stop-and-reverse)" }] },
  identities: ["Gaston Sanchez"],
  profile: {
    "kind": "person",
    "mastery": [
      "EasyLanguage",
      "TRIX"
    ],
    "summary": "Gaston Sanchez of Omega Research wrote the EasyLanguage Traders' Tips of Technical Analysis of Stocks & Commodities in the 1990s. This profile rests on the V15:8 Traders' Tips page that prints a TRIX system.",
    "known_for": [
      "EasyLanguage Traders' Tips"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "trixsc": {"type":"article","people":["Gaston Sanchez"]},
  },
} satisfies AuthorFile;
