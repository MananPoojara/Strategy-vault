import type {AuthorFile} from '../author-files';

export default {
  order: 2915,
  author: { id: "trendfollowing", name: "Trend Following (Trading University)", tagline: "Trend Following Manifesto · alternative trend-following entries", books: [
        { id: "tfmae", sourceIds: [], readerPaths: [], title: "Trend Following Manifesto: Alternative Entries", year: 2005, blurb: "trendfollowing.com · 75-day Bollinger band, 75-day average, 50/75 crossover and 75-day highest high entries with their exits" },
  ], },
  identities: ["Trend Following", "trendfollowing.com", "Trading University"],
  profile: {
    "kind": "organisation",
    "mastery": [
      "Trend following",
      "Breakout entries"
    ],
    "summary": "Trend Following / Trading University publishes a course on trend-following entries, ATR stops and pyramiding. This profile rests on the Alternative Entries guide only.",
    "known_for": [
      "Trend Following Manifesto"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tfmae": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
