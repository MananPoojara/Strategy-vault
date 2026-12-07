import type {AuthorFile} from '../author-files';

export default {
  order: 2907,
  author: { id: "mbryant", name: "Michael R. Bryant", tagline: "Stocks & Commodities · position sizing with Monte Carlo", books: [
    { id: "brymc", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V19/C02"], title: "Position Sizing With Monte Carlo Simulation (Bryant, S&C V.19:2)", year: 2001, blurb: "Bryant · the article's example system on E-mini S&P futures: buy three quarters of yesterday's range above yesterday's high after an up close, $1,000 stop, out on the first profitable open" }] },
  identities: ["Michael R. Bryant"],
  profile: {
    "kind": "person",
    "mastery": [
      "Futures systems",
      "Position sizing"
    ],
    "summary": "Michael R. Bryant wrote 'Position Sizing With Monte Carlo Simulation' (Technical Analysis of Stocks & Commodities, February 2001). This profile rests on that article and its example breakout system.",
    "known_for": [
      "Monte Carlo position sizing"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "brymc": {"type":"article","people":["Michael R. Bryant"]},
  },
} satisfies AuthorFile;
