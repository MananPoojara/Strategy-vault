import type {AuthorFile} from '../author-files';

export default {
  order: 3154,
  author: { id: "schua", name: "Sammy Chua", tagline: "Day Trade Your Way to Financial Freedom · MACD crossover", books: [
    { id: "schmacd", sourceIds: [], readerPaths: [], title: "Sammy Chua's Day Trade Your Way to Financial Freedom", year: 2005, blurb: "Sammy Chua · chapter 9: MACD (12, 26, 9) crossover, buy when the MACD line closes above its signal line, sell and sell short when it closes below" }] },
  identities: ["Sammy Chua"],
  profile: {
    "kind": "person",
    "mastery": [
      "Day trading",
      "Technical analysis"
    ],
    "summary": "Sammy Chua wrote Day Trade Your Way to Financial Freedom (Wiley, 2005). This profile rests on that book only.",
    "known_for": [
      "Day Trade Your Way to Financial Freedom"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "schmacd": {"type":"book","people":["Sammy Chua"]},
  },
} satisfies AuthorFile;
