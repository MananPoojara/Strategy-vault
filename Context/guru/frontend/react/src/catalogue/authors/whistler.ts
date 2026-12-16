import type {AuthorFile} from '../author-files';

export default {
  order: 2911,
  author: { id: "whistler", name: "Mark Whistler", tagline: "Macro to Micro Volatility Trading · the Quad CCI trend re-entry", books: [
    { id: "whqcci", sourceIds: [], readerPaths: ["Jitin Own Folder/#Jitin/Reference/Documents/Understanding Financial Markets/Mark Whistler - Macro to Micro Volatility Trading-Mark Whistler (2011).pdf"], title: "Macro to Micro Volatility Trading", year: 2011, blurb: "Mark Whistler · Quad CCI strategy: 14, 50, 100 and 200-period CCI with a 1.25 standard deviation containment band (run on index bars); the volatility and probability chapters give no complete rule" },
  ], },
  identities: ["Mark Whistler"],
  profile: {
    "kind": "person",
    "mastery": [
      "Volatility trading",
      "Technical indicators"
    ],
    "summary": "Mark Whistler writes on volatility, forex and swing trading. This profile rests on his Macro to Micro Volatility Trading guide only.",
    "known_for": [
      "Macro to Micro Volatility Trading"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "whqcci": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
