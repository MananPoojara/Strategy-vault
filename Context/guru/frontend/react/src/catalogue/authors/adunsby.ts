import type {AuthorFile} from '../author-files';

export default {
  order: 3341,
  author: { id: "adunsby", name: "Adam Dunsby", tagline: "Commodity Investing · the 100-day moving average trend rule on commodity futures", books: [
    { id: "dunci", sourceIds: [], readerPaths: ["#Trash/Heet/Trading Books 2/Adam Dunsby - Commodity Investing/Adam Dunsby - Commodity Investing.pdf"], title: "Commodity Investing: Maximizing Returns through Fundamental Analysis", year: 2008, blurb: "Dunsby, Eckstein, Gaspar, Mulholland · ch.20 trend following: long while the price is above its 100-day moving average, short while below, always in; run on the held commodity futures" }] },
  identities: ["Adam Dunsby"],
  sourceReview: {
    "dunci": {"type":"book","people":["Adam Dunsby"]},
  },
} satisfies AuthorFile;
