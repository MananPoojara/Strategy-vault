import type {AuthorFile} from '../author-files';

export default {
  order: 2912,
  author: { id: "jurik", name: "Mark Jurik", tagline: "Jurik Research · neural network application notes and the optimal-phase moving average crossover", books: [
    { id: "jurik", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/Mark Jurik - Neural Networks & Financial Forecasting (jurikres.com)/Jurik Research.Neural Networks and Financial Forecasting.pdf"], title: "Neural Networks & Financial Forecasting: Application Notes", year: 2000, blurb: "Mark Jurik · Application Notes 1 and 2: two exponential moving averages whose difference is advanced in phase by adding five times its slope, stop and reverse at zero (run on daily closes as a declared adaptation)" },
    { id: "jctra", sourceIds: [], readerPaths: ["Trading Books 1/Mark Jurik - Computerized Trading. Maximizing Day Trading and Overnight Profits/Mark Jurik - Computerized Trading. Maximizing Day Trading and Overnight Profits.pdf"], title: "Computerized Trading: Maximizing Day Trading and Overnight Profits (chapter 14, Strasser)", year: 1999, blurb: "Jurik (ed.) · chapter 14 (Strasser): the S&P 500 traded from the T-bond, the Intermarket Moving Average (27-day average cross, 320 trades printed) and Intermarket Three (transformed T-bond line, 3 and 9-bar momentum filters, $17,000 trailing stop, 195 trades printed; US only); trade counts compared, dollars not" },
  ], },
  identities: ["Mark Jurik","Murray Strasser"],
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
    "jctra": {"type":"book","people":["Mark Jurik","Murray Strasser"]},
  },
} satisfies AuthorFile;
