import type {AuthorFile} from '../author-files';

export default {
  order: 3129,
  author: { id: "kschap", name: "Keith Schap", tagline: "The Complete Guide to Spread Trading · the KC wheat / Chicago corn protein-indifference spread on Norgate continuous contracts; the other chapters are view-driven examples", books: [
    { id: "scgsp", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Keith Schap - The Complete Guide to Spread Trading/The Complete Guide to Spread Trading.pdf"], title: "The Complete Guide to Spread Trading", year: 2005, blurb: "Schap, 2005 · ch.8: indifference price of wheat = 1.8335 x corn, buy the spread one standard deviation above its mean, sell one below, unwind at the mean, coded and held (five counted choices: the book's mean and SD are one in-sample month), no result published; the calendar-spread and option chapters are discretionary and not coded" }] },
  identities: ["Keith Schap"],
  sourceReview: {
    "scgsp": {"type":"book","people":["Keith Schap"]},
  },
} satisfies AuthorFile;
