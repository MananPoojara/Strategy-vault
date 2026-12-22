import type {AuthorFile} from '../author-files';

export default {
  order: 2051,
  author: { id: "farmstrong", name: "Frank Armstrong", tagline: "Investment adviser · asset allocation over stock picking and timing", books: [
    { id: "fasi", sourceIds: ["D057201"], readerPaths: [], title: "Investment Strategies for the 21st Century", year: 2000, blurb: "Armstrong · the naive 60/40 portfolio: 60% S&P 500 and 40% corporate/government bonds, rebalanced once a year (ch.12, p.194)" }] },
  identities: ["Frank Armstrong"],
  sourceReview: {
    "fasi": {"type":"book","people":["Frank Armstrong"]},
  },
} satisfies AuthorFile;
