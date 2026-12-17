import type {AuthorFile} from '../author-files';

export default {
  order: 3114,
  author: { id: "aeng", name: "Eng (Day Trader's Manual)", tagline: "Day trading · Crabel's two-day open-gap pattern in live cattle", books: [
    { id: "engcrab", sourceIds: [], readerPaths: ["#Trash/Heet/Trading Books 1/William Eng - The Day Trader's Manual. Theory, Art, and Science of Profitable Short-Term Investing/William Eng - The Day Trader's Manual.pdf"], title: "The Day Trader's Manual", year: 1993, blurb: "Eng · Crabel: after two opens each above the prior close, sell the day-2 open and close out at the day-2 close (live cattle: 1390 trades, 46% winners)" }] },
  identities: ["William F. Eng"],
  sourceReview: {
    "engcrab": {"type":"book","people":["William F. Eng"]},
  },
} satisfies AuthorFile;
