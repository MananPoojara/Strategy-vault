import type {AuthorFile} from '../author-files';

export default {
  order: 3295,
  author: { id: "hmgartley", name: "H. M. Gartley", tagline: "Profits in the Stock Market (1935) · averages, lines, gaps and triangles of the Dow", books: [
    { id: "gtpsm", sourceIds: [], readerPaths: ["D056717 Profits in the Stock Market (Gartley, Lambert-Gann 1981 reprint), pdf pp.206-318 and Appendix III"], title: "Profits in the Stock Market", year: 1935, blurb: "H. M. Gartley, 1935 course (1981 reprint) · counter-move after seven closes, Moment's line break-out, weekly three-average system, gap retest, island reversal, and Floss's barometer. The dynamite triangle is held (order inside the entry day unknown in over 5% of trades). The 25-day average rule is held: the book's own 1919-1933 Table 5 is not reproduced on the held Dow series" }] },
  identities: ["H. M. Gartley", "Harold M. Gartley"],
  sourceReview: {
    "gtpsm": {"type":"book","people":["H. M. Gartley"]},
  },
} satisfies AuthorFile;
