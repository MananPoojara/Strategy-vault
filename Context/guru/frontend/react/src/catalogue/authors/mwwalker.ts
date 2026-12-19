import type {AuthorFile} from '../author-files';

export default {
  order: 3193,
  author: { id: "mwwalker", name: "Myles Wilson Walker", tagline: "Astro-timed trading · the 50-day average entry", books: [
    { id: "pfwlk", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/Myles Wilson Walker - Profitable Forecasting/Myles Wilson Walker - Profitable Forecasting.pdf"], title: "Profitable Forecasting", year: 2004, blurb: "Walker \u00b7 the 50-day average close-through, a buy stop above that day's high, a stop trailing under the last two-day range (soybean charts, no result table)" }] },
  identities: ["Myles Wilson Walker"],
  sourceReview: {
    "pfwlk": {"type":"book","people":["Myles Wilson Walker"]},
  },
} satisfies AuthorFile;
