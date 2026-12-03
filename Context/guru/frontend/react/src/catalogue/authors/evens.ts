import type {AuthorFile} from '../author-files';

export default {
  order: 2904,
  author: { id: "evens", name: "Stuart Evens", tagline: "Stocks & Commodities · Bollinger Bands with RSI confirmation", books: [
    { id: "evbb", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V17/C03"], title: "Bollinger Bands (Evens, S&C V.17:3; Traders' Tips strategy)", year: 1999, blurb: "Evens · Bollinger Bands (20, 2) with RSI confirmation: a low under the lower band with RSI(20) under 30 reverses to long, a high over the upper band with RSI over 70 reverses to short (the Traders' Tips pages print the TechniFilter strategy)" }] },
  identities: ["Stuart Evens"],
  profile: {
    "kind": "person",
    "mastery": [
      "Bollinger Bands",
      "RSI"
    ],
    "summary": "Stuart Evens wrote 'Bollinger Bands' (Technical Analysis of Stocks & Commodities, March 1999). This profile rests on the Traders' Tips pages of that issue that print the band and RSI strategy.",
    "known_for": [
      "Bollinger Bands with RSI confirmation"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "evbb": {"type":"article","people":["Stuart Evens"]},
  },
} satisfies AuthorFile;
