import type {AuthorFile} from '../author-files';

export default {
  order: 3107,
  author: { id: "hilpisch", name: "Yves Hilpisch", tagline: "Python for Finance · the SMA 42/252 crossover on Apple stock", books: [
        { id: "hpfin", sourceIds: [], readerPaths: [], title: "Python for Finance: Mastering Data-Driven Finance", year: 2018, blurb: "Yves Hilpisch · the SMA(42) / SMA(252) long-short crossover (Chapter 15)" },
  ], },
  identities: ["Yves Hilpisch"],
  profile: {
    "kind": "person",
    "mastery": [
      "Python for finance",
      "Algorithmic trading"
    ],
    "summary": "Yves Hilpisch writes on data-driven finance and algorithmic trading in Python. This profile rests on his Python for Finance book only.",
    "known_for": [
      "Python for Finance"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hpfin": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
