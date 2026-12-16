import type {AuthorFile} from '../author-files';

export default {
  order: 3108,
  author: { id: "steveburns", name: "Steve Burns", tagline: "How I Made Money Using the Nicolas Darvas System · the Chapter 9 box-breakout rules", books: [
        { id: "bdarv", sourceIds: [], readerPaths: [], title: "How I Made Money Using the Nicolas Darvas System, Which Made Him $2,000,000 in the Stock Market", year: 2011, blurb: "Steve Burns · Darvas box breakout with a buy stop, a box-trailed stop, a 10% maximum stop and a 20% give-back limit (Chapter 9 Rules)" },
  ], },
  identities: ["Steve Burns"],
  profile: {
    "kind": "person",
    "mastery": [
      "Stock trading",
      "Trend following"
    ],
    "summary": "Steve Burns writes on rule-based stock trading, including a modern summary of the Darvas box method. This profile rests on this one book only.",
    "known_for": [
      "How I Made Money Using the Nicolas Darvas System"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bdarv": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
