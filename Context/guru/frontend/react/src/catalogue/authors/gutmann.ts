import type {AuthorFile} from '../author-files';

export default {
  order: 3118,
  author: { id: "gutmann", name: "Gutmann (The Very Latest E-Mini Trading)", tagline: "Day trading · the simple opening gap strategy", books: [
    { id: "gutgap", sourceIds: [], readerPaths: ["Trading Knowledge I/Michael J.Gutmann - The Very Latest E-Mini Trading/The_Very_Latest_E-Mini_Trading_Michael_J_Gutmann.pdf"], title: "The Very Latest E-Mini Trading", year: 2009, blurb: "Gutmann: fade the opening gap after the first minute, tight stop, trailing stop that gives back half the profit, out at the close (the book's own ES back-test figures are not reproduced)" }] },
  identities: ["Michael J. Gutmann"],
  sourceReview: {
    "gutgap": {"type":"book","people":["Michael J. Gutmann"]},
  },
} satisfies AuthorFile;
