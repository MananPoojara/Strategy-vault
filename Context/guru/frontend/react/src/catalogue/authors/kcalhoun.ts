import type {AuthorFile} from '../author-files';

export default {
  order: 3122,
  author: { id: "kcalhoun", name: "Ken Calhoun (Daytrading University)", tagline: "Day trading · the two-day high breakout", books: [
    { id: "cal5", sourceIds: [], readerPaths: ["Trading Knowledge III/!PDFs/5 Winning Chart Patterns.pdf"], title: "5 Winning Chart Patterns Every Daytrader Needs to Know", year: 2004, blurb: "Calhoun: buy 0.30 over the whole number above yesterday's high between 9:40 and 11:00, a stop of .2 to .3, out within 15 minutes (the ebook reports no results)" }] },
  identities: ["Ken Calhoun"],
  sourceReview: {
    "cal5": {"type":"ebook","people":["Ken Calhoun"]},
  },
} satisfies AuthorFile;
