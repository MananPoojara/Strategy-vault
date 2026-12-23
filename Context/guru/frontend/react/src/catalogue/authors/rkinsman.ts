import type {AuthorFile} from '../author-files';

export default {
  order: 3367,
  author: { id: "rkinsman", name: "Robert Kinsman", tagline: "Hidden Patterns \u00b7 stock pattern recognition on smoothed NYSE breadth", books: [
    { id: "hpat", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Robert Kinsman - Hidden Patterns/Hidden Patterns by Robert Kinsman.pdf"], title: "Hidden Patterns", year: 1994, blurb: "Robert Kinsman · buy patterns read from smoothed NYSE advance-decline breadth and the S&P 500." },
  ], },
  identities: ["Robert Kinsman"],
  profile: {
    "kind": "person",
    "mastery": ["Market breadth", "Market timing"],
    "summary": "Robert Kinsman wrote on recognising stock market turning points from smoothed NYSE breadth. This profile rests on this one book only.",
    "known_for": ["Hidden Patterns"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hpat": {"type":"book","people":["Robert Kinsman"]},
  },
} satisfies AuthorFile;
