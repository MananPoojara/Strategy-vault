import type {AuthorFile} from '../author-files';

export default {
  order: 3299,
  author: { id: "dahlquist", name: "Julie Dahlquist and Richard Bauer", tagline: "Stock gaps \u00b7 the long-after-a-gap rule of Table 4.1 is coded on the 53 US index and ETF series (two counted choices; no stock run)", books: [
    { id: "tagaps", sourceIds: [], readerPaths: ["D041701 Technical Analysis of Gaps (Dahlquist and Bauer 2012), Ch.4 printed pp.72-76"], title: "Technical Analysis of Gaps", year: 2012, blurb: "Dahlquist and Bauer, 2012 \u00b7 a gap up is a low above the previous high, a gap down a high below the previous low; buy the next open, sell the close of Day N (1 to 30); Table 4.1 is for all US stocks and is compared, not reproduced, on our index and ETF series; US instruments only, and the candle, volume and relative-price sub-rules are not coded" },
  ] },
  identities: ["Julie Dahlquist", "Richard Bauer"],
  profile: {
    "kind": "person",
    "mastery": [
      "Technical analysis of stocks"
    ],
    "summary": "Julie Dahlquist and Richard Bauer wrote Technical Analysis of Gaps (2012), a study of what US stocks do after a price gap. This profile rests on the book itself.",
    "known_for": [
      "Technical Analysis of Gaps"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tagaps": {"type":"book","people":["Julie Dahlquist","Richard Bauer"]},
  },
} satisfies AuthorFile;
