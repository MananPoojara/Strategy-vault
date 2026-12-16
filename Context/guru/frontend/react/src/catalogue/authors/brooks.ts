import type {AuthorFile} from '../author-files';

export default {
  order: 3120,
  author: { id: "brooks", name: "Brooks (Trading Price Action Trends)", tagline: "Day trading · the 20-gap-bar pullback to the 20 EMA", books: [
    { id: "brooks", sourceIds: [], readerPaths: ["Kripal Sir/KRIPAL OLD Hard Disk/Telegram Books/4_2930460481029494.pdf"], title: "Trading Price Action Trends", year: 2012, blurb: "Brooks: after 20 five-minute bars off the 20 EMA, buy the pullback limit one tick over it and exit on a test of the trend high (guidance, no results table in the book)" },
    { id: "brooksh2", sourceIds: [], readerPaths: ["Manan Pujara/Objective rule based biblography/Al Brooks/Trading Price Action Reversals - Internet Archive.pdf"], title: "Trading Price Action Reversals", year: 2012, blurb: "Brooks: the high 2 pullback to the 20 EMA in a bull trend (buy stop over the signal bar, half off at 1R, swing-low trail); the rule is coded but held (more than four counted choices); the book's 60-70% figures are the author's estimates" }] },
  identities: ["Al Brooks"],
  sourceReview: {
    "brooks": {"type":"book","people":["Al Brooks"]},
    "brooksh2": {"type":"book","people":["Al Brooks"]},
  },
} satisfies AuthorFile;
