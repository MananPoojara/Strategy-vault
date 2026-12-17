import type {AuthorFile} from '../author-files';

export default {
  order: 3133,
  author: { id: "dobrien", name: "Daniel J. O'Brien (Secrets of Floor Traders)", tagline: "Floor-trader day patterns · the smallest day in eight", books: [
    { id: "obnr8", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Dan O´Brien - Secrets of Floor Traders II/Secrets of Floor Traders Part 2.pdf"], title: "The Secrets of Floor Traders, Part 2", year: 2002, blurb: "O'Brien: the smallest day in 8 days, a buy stop at its high and a sell stop at its low on the next day with the other order as the stop; the book prints a chart with two marked days and no statistics" }] },
  identities: ["Daniel J. O'Brien"],
  sourceReview: {
    "obnr8": {"type":"book","people":["Daniel J. O'Brien"]},
  },
} satisfies AuthorFile;
