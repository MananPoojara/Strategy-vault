import type {AuthorFile} from '../author-files';

export default {
  order: 3370,
  author: { id: "javivol", name: "Alireza Javaheri", tagline: "Volatility modelling · do option prices overstate the downside skew", books: [
    { id: "javivol", sourceIds: [], readerPaths: ["D058251 Inside Volatility Arbitrage, ch.3"], title: "Inside Volatility Arbitrage: The Secrets of Skewness", year: 2005, blurb: "Ch.3 example: buy a call 10% above the index, sell a put 10% below, hedge the direction daily; runs on SPY with real option prices." },
  ] },
  identities: ["Alireza Javaheri"],
  profile: {
    "kind": "person",
    "mastery": ["Stochastic volatility models", "Option skew"],
    "summary": "Javaheri wrote a book on estimating volatility models from price series and option prices. This profile rests on that book only.",
    "known_for": ["Inside Volatility Arbitrage"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "javivol": {"type":"book","people":["Alireza Javaheri"]},
  },
} satisfies AuthorFile;
