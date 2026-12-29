import type {AuthorFile} from '../author-files';

export default {
  order: 3400,
  author: { id: "bkmarcus", name: "Bodie, Kane & Marcus", tagline: "Essentials of Investments · asset allocation", books: [
    { id: "bkmess", sourceIds: ["D053741"], readerPaths: [], title: "Essentials of Investments", year: 2003, blurb: "Bodie, Kane and Marcus, fifth edition · age-based stock and bond mix; safety-first shifting; 70/20/10 world mix · the book reports no result" }] },
  identities: ["Zvi Bodie", "Alex Kane", "Alan J. Marcus"],
  sourceReview: {
    "bkmess": {"type":"book","people":["Zvi Bodie","Alex Kane","Alan J. Marcus"]},
  },
} satisfies AuthorFile;
