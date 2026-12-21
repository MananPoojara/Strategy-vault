import type {AuthorFile} from '../author-files';

export default {
  order: 3363,
  author: { id: "kotok", name: "David Kotok & Franco Sciarretta", tagline: "Invest in Europe Now! · the relative-strength basket (10 best one-year price performers, rebalanced every three years), run on the vault's S&P 500 basket (labelled universe change)", books: [
    { id: "kotok", sourceIds: [], readerPaths: ["D044842 Invest in Europe Now! (Kotok, Sciarretta et al., 2009)"], title: "Invest in Europe Now!", year: 2009, blurb: "Kotok, Sciarretta et al., 2009 · ten stocks with the highest 12-month price ratio, equal weight, rebalanced every three years (book-reported 14.4 percent a year 1998-2007 on EURO STOXX, not reproduced)" }] },
  identities: ["David Kotok", "Franco Sciarretta"],
  sourceReview: {
    "kotok": {"type":"book","people":["David Kotok","Franco Sciarretta"]},
  },
} satisfies AuthorFile;
