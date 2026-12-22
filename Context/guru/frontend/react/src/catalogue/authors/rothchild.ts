import type {AuthorFile} from '../author-files';

export default {
  order: 3365,
  author: { id: "rothchild", name: "John Rothchild", tagline: "The Bear Book · the O'Higgins 5 Stock rule (the 5 worst one-year price performers of the Dow, rebalanced yearly), run on the vault's Dow basket (undated members, labelled)", books: [
    { id: "rothbb", sourceIds: [], readerPaths: ["D055431 The Bear Book (Rothchild, 1998)"], title: "The Bear Book", year: 1998, blurb: "Rothchild, 1998 · buy last year's five worst Dow performers each year end, equal weight (book Exhibit 15 lists six down years only, not reproduced)" }] },
  identities: ["John Rothchild"],
  sourceReview: {
    "rothbb": {"type":"book","people":["John Rothchild"]},
  },
} satisfies AuthorFile;
