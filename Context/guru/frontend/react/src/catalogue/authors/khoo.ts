import type {AuthorFile} from '../author-files';

export default {
  order: 3192,
  author: { id: "khoo", name: "Adam Khoo and Conrad Alvin Lim", tagline: "Singapore trader-educators \u00b7 the momentum chapter's moving-average cross with a 10% stop is coded; value investing and the options chapters need fundamentals and option chains", books: [
    { id: "skmi", sourceIds: [], readerPaths: ["/mnt/research/Trading Knowledge II/Adam Khoo - Secrets of Millionaire Investors/secretsofmillionaireinvestors.pdf"], title: "Secrets of Millionaire Investors", year: 2007, blurb: "Khoo and Lim \u00b7 buy when the price crosses over the 50-day average, sell on a cross back under, a 10% stop that trails 10% under the high; four counted choices; the six fundamental screens are not coded; the Nov-Apr seasonal is the best-six-months card already live" },
  ] },
  identities: ["Adam Khoo", "Conrad Alvin Lim"],
  profile: {
    "kind": "person",
    "mastery": [
      "Investor education"
    ],
    "summary": "Adam Khoo and Conrad Alvin Lim wrote Secrets of Millionaire Investors (2007), a Singapore investing primer on value investing, momentum investing and options. This profile rests on the book itself.",
    "known_for": [
      "Secrets of Millionaire Investors"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "skmi": {"type":"book","people":["Adam Khoo","Conrad Alvin Lim"]},
  },
} satisfies AuthorFile;
