import type {AuthorFile} from '../author-files';

export default {
  order: 1807,
  author: { id: "tloton", name: "Tony Loton", tagline: "Stop Orders · the combined trailing stop buy / sell index rule, run on the vault's daily indices", books: [
    { id: "lotso", sourceIds: [], readerPaths: ["Trading Knowledge I/Tony Loton - Stop Orders/1906659281.pdf"], title: "Stop Orders: A Practical Guide to Using Stop Orders for Traders and Investors", year: 2009, blurb: "Loton · trail the market down and buy when it turns up by the buy distance, trail it up and sell when it turns down by the sell distance; the two printed settings, 1% / 10% and 20% / 10%" }] },
  identities: ["Tony Loton"],
  sourceReview: {
    "lotso": {"type":"book","people":["Tony Loton"]},
  },
} satisfies AuthorFile;
