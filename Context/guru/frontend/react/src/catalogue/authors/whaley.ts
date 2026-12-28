import type {AuthorFile} from '../author-files';

export default {
  order: 3399,
  author: { id: "whaley", name: "Robert Whaley", tagline: "Derivatives · commodity spreads", books: [
    { id: "whder", sourceIds: ["D054059"], readerPaths: [], title: "Derivatives: Markets, Valuation, and Risk Management", year: 2006, blurb: "Whaley, 2006 · ch.21 reverse soybean crush: sell soybeans, buy meal and oil when processing loses money · the book reports no result" }] },
  identities: ["Robert Whaley", "Robert E. Whaley"],
  sourceReview: {
    "whder": {"type":"book","people":["Robert Whaley"]},
  },
} satisfies AuthorFile;
