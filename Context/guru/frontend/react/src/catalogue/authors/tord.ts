import type {AuthorFile} from '../author-files';

export default {
  order: 3194,
  author: { id: "tord", name: "Tim Ord", tagline: "Price and volume · the weekly momentum crossover", books: [
    { id: "ordspv", sourceIds: [], readerPaths: ["#Trash/Heet/Trading Books 1/Tim Ord - The Secret Science of Price and Volume Techniques for Spotting Market Trends, Hot Sectors, and the Best Stocks/Tim Ord - The Secret Science of Price and Volume.pdf"], title: "The Secret Science of Price and Volume", year: 2008, blurb: "Ord \u00b7 the weekly Price Momentum Oscillator crossing its 10-week exponential average on the Nasdaq, S&P 500 and NYSE (qualitative chart results, no result table)" }] },
  identities: ["Tim Ord"],
  sourceReview: {
    "ordspv": {"type":"book","people":["Tim Ord"]},
  },
} satisfies AuthorFile;
