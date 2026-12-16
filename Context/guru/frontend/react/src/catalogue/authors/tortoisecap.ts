import type {AuthorFile} from '../author-files';

export default {
  order: 2840,
  author: { id: "tortoisecap", name: "Tortoise Capital Management", tagline: "ETF seminar · the ETF volatility swing system", books: [
    { id: "tcetfv", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Tortoise Capital EFT Seminar (tortoisecapital.com)/CaseStudies/CaseStudies(many)/ETFseminar1.pdf"], title: "ETF Seminar: the ETF Volatility Swing System (ETFV)", year: 2004, blurb: "Tortoise Capital · buy a close stretched under the 10-day average in a 200-day uptrend (1% per 15% of 40-day volatility), add while it repeats, leave after a close back over the average; shorts mirror it" }] },
  identities: [],
  profile: {
    "kind": "collection",
    "mastery": [
      "ETF trading",
      "Short-term swing"
    ],
    "summary": "Tortoise Capital Management's ETF seminar slides (2004) teach an ETF core portfolio and a six-rule volatility swing system for the main US index ETFs. This profile rests on the slides themselves.",
    "known_for": [
      "ETF Volatility Swing System"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tcetfv": {"type":"course_manual","people":["Tortoise Capital Management"]},
  },
} satisfies AuthorFile;
