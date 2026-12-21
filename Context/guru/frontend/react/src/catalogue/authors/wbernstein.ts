import type {AuthorFile} from '../author-files';

export default {
  order: 3364,
  author: { id: "wbernstein", name: "William J. Bernstein", tagline: "The Intelligent Asset Allocator · the simpleton's portfolio: four index funds at 25% each, rebalanced every year-end", books: [
    { id: "iaa", sourceIds: ["D050778"], readerPaths: [], title: "The Intelligent Asset Allocator", year: 2001, blurb: "Bernstein, 2001 · one quarter each in US large stocks, US small stocks, foreign stocks and a short-term bond fund, rebalanced back to equal size each year-end (no results printed for this mix)" }] },
  identities: ["William J. Bernstein"],
  sourceReview: {
    "iaa": {"type":"book","people":["William J. Bernstein"]},
  },
} satisfies AuthorFile;
