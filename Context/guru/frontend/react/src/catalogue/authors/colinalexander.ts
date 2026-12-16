import type {AuthorFile} from '../author-files';

export default {
  order: 3109,
  author: { id: "colinalexander", name: "Colin Alexander", tagline: "Streetsmart Guide to Timing the Stock Market · the monthly On Balance Volume crossover", books: [
        { id: "csgts", sourceIds: [], readerPaths: [], title: "The Streetsmart Guide to Timing the Stock Market: When to Buy, Sell, and Sell Short", year: 2005, blurb: "Colin Alexander · OBV 1 crossing its rising ten-month average on the monthly chart (rule 3, OBV chapter)" },
  ], },
  identities: ["Colin Alexander"],
  profile: {
    "kind": "person",
    "mastery": [
      "Stock market timing",
      "Technical analysis"
    ],
    "summary": "Colin Alexander writes on timing stock purchases and sales with trend, volume and monthly charts. This profile rests on this one book only.",
    "known_for": [
      "The Streetsmart Guide to Timing the Stock Market"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "csgts": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
