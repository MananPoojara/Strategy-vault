import type {AuthorFile} from '../author-files';

export default {
  order: 3109,
  author: { id: "colinalexander", name: "Colin Alexander", tagline: "Streetsmart Guide to Timing the Stock Market · the monthly On Balance Volume crossover", books: [
        { id: "csgts", sourceIds: [], readerPaths: [], title: "The Streetsmart Guide to Timing the Stock Market: When to Buy, Sell, and Sell Short", year: 2005, blurb: "Colin Alexander · OBV 1 crossing its rising ten-month average on the monthly chart (rule 3, OBV chapter) · also Price Rule 6, the Trend Continuation Rule: a single reversal bar closing in the top (bottom) 25% with the 25 and 40 bar averages confirming on the daily, weekly and monthly charts, stop at the entry bar, higher-low monthly trailing stop (pdf 144)" },
        { id: "alxtt", sourceIds: [], readerPaths: ["D039297 Timing Techniques for Commodity Futures Markets (Alexander, McGraw-Hill 2008), ch.16 Table 16-1 pp.167-169"], title: "Timing Techniques for Commodity Futures Markets (Alexander)", year: 2008, blurb: "Alexander, McGraw-Hill 2008 \u00b7 chapter 16, the presidential cycle of Table 16-1: buy the Dow Jones Industrial Average in the last week of October two years before the election, sell in the first week of January after it; run on the Dow and its ETF DIA, unverified (the table prints a price per cycle taken on different days inside the two windows); the bar-pattern price rules, checklists and day-trading chapters are discretionary and are not coded" },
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
    "alxtt": {"type":"book","people":["Colin Alexander"]},
  },
} satisfies AuthorFile;
