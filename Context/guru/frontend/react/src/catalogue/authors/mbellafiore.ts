import type {AuthorFile} from '../author-files';

export default {
  order: 3131,
  author: { id: "mbellafiore", name: "Mike Bellafiore (The PlayBook)", tagline: "Prop-desk plays · GMan's pullback trade", books: [
    { id: "bellpb", sourceIds: [], readerPaths: ["Prasad/ALL BOOKS/[Mike_Bellafiore]_The_PlayBook-_An_Inside_Look_at_(z-lib.org).pdf"], title: "The PlayBook: An Inside Look at How to Think Like a Professional Trader", year: 2014, blurb: "Bellafiore: GMan's pullback trade (a volume drive, a four-bar pullback, a buy on the close above the trend line); the rule is coded on NIFTY futures but held (more than four counted choices); the book's win-rate remark is not shown as a result" }] },
  identities: ["Mike Bellafiore"],
  sourceReview: {
    "bellpb": {"type":"book","people":["Mike Bellafiore"]},
  },
} satisfies AuthorFile;
