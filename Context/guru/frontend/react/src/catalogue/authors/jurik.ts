import type {AuthorFile} from '../author-files';

export default {
  order: 2912,
  author: { id: "jurik", name: "Mark Jurik", tagline: "Jurik Research · neural network application notes and the optimal-phase moving average crossover", books: [
    { id: "jurik", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/Mark Jurik - Neural Networks & Financial Forecasting (jurikres.com)/Jurik Research.Neural Networks and Financial Forecasting.pdf"], title: "Neural Networks & Financial Forecasting: Application Notes", year: 2000, blurb: "Mark Jurik · Application Notes 1 and 2: two exponential moving averages whose difference is advanced in phase by adding five times its slope, stop and reverse at zero (run on daily closes as a declared adaptation)" },
  ], },
  identities: ["Mark Jurik"],
  profile: {
    "kind": "person",
    "mastery": [
      "Technical indicators",
      "Neural networks"
    ],
    "summary": "Mark Jurik founded Jurik Research, which sold neural network and filter tools to traders. This profile rests on his Application Notes collection only.",
    "known_for": [
      "Neural Networks & Financial Forecasting"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "jurik": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
