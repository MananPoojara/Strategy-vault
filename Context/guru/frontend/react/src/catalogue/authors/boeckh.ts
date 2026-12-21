import type {AuthorFile} from '../author-files';

export default {
  order: 3363,
  author: { id: "boeckh", name: "J. Anthony Boeckh", tagline: "The Great Reflation · the 3-month and 9-month moving average rule on the S&P 500", books: [
    { id: "bkgr", sourceIds: ["D044664"], readerPaths: ["Trading Knowledge I/J.Anthony Boeckh - The Great Reflation"], title: "The Great Reflation", year: 2010, blurb: "J. Anthony Boeckh · Ch.8 statistical tools: buy when the 3-month average of the S&P 500 is at least 1 percent above the 9-month average, sell when it is at least 1 percent below (run long-only, weekly, as an adaptation)" }] },
  identities: ["J. Anthony Boeckh", "Anthony Boeckh"],
  sourceReview: {
    "bkgr": {"type":"book","people":["J. Anthony Boeckh"]},
  },
} satisfies AuthorFile;
