import type {AuthorFile} from '../author-files';

export default {
  order: 3167,
  author: { id: "hardle", name: "Härdle, Kleinow and Stahl", tagline: "Applied Quantitative Finance · long memory effects trading strategy", books: [
    { id: "aqfin", sourceIds: [], readerPaths: [], title: "Applied Quantitative Finance", year: 2002, blurb: "Härdle, Kleinow, Stahl · chapter 14: long the voting share and short the non-voting share when their log price difference breaks its M-day minimum, the inverse at the maximum, stop and reverse · run on US dual-class share pairs from the vault basket files (the book's German pairs are not held), as a declared adaptation" }] },
  identities: ["Wolfgang Härdle", "Torsten Kleinow", "Gerhard Stahl"],
  sourceReview: {
    "aqfin": {"type":"book","people":["Wolfgang Härdle","Torsten Kleinow","Gerhard Stahl"]},
  },
} satisfies AuthorFile;
