import type {AuthorFile} from '../author-files';

export default {
  order: 3342,
  author: { id: "abenner", name: "Samuel Benner", tagline: "Benner's Prophecies · the printed low-year / high-year cycle of hog and corn prices", books: [
    { id: "bnprf", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Samuel Benner - Benner's Prophecies of Future Ups and Down/Benner's Prophecies of Future Ups and Down.pdf"], title: "Benner's Prophecies of Future Ups and Downs in Prices", year: 1884, blurb: "Benner · hogs pp.64-68, corn pp.79-80: buy at the start of the printed low-priced year, sell at the end of the high-priced year three years later; run on the held lean hog and corn futures with the cycle extended by the printed 5/6-year alternation" }] },
  identities: ["Samuel Benner"],
  sourceReview: {
    "bnprf": {"type":"book","people":["Samuel Benner"]},
  },
} satisfies AuthorFile;
