import type {AuthorFile} from '../author-files';

export default {
  order: 3295,
  author: { id: "hmgartley", name: "H. M. Gartley", tagline: "Profits in the Stock Market (1935) · the 25-day moving average of the Dow plotted three days ahead, stop and reverse on every close through it", books: [
    { id: "gtpsm", sourceIds: [], readerPaths: ["D056717 Profits in the Stock Market (Gartley, Lambert-Gann 1981 reprint), Ch.XI Moving Averages pdf pp.281-283 and Appendix III"], title: "Profits in the Stock Market", year: 1935, blurb: "H. M. Gartley, 1935 course (1981 reprint) · the 25-day average of the Dow Jones Industrial closes plotted three days ahead, stop and reverse at the close whenever the close crosses it; HELD: the rule is coded but the book's own 1919-1933 Table 5 is not reproduced on the held Dow series, so no results are published" }] },
  identities: ["H. M. Gartley", "Harold M. Gartley"],
  sourceReview: {
    "gtpsm": {"type":"book","people":["H. M. Gartley"]},
  },
} satisfies AuthorFile;
