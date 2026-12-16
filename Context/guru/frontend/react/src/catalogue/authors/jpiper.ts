import type {AuthorFile} from '../author-files';

export default {
  order: 3123,
  author: { id: "jpiper", name: "John Piper (The Fortune Strategy)", tagline: "Index futures and options · the first-hour breakout", books: [
    { id: "pifh", sourceIds: [], readerPaths: ["Trading Knowledge I/John Piper - The Fortune Strategy. An Instruction Manual (johnpiperstrading.com)/thefortunestrategycourse.pdf"], title: "The Fortune Strategy: How to Turn $250 into $250,000", year: 2006, blurb: "Piper: first-hour breakout on the S&P (45-minute range, 0.30 beyond it, midpoint stop, 50% profit stop at 6 points, reverse before 1 pm, out at the close); the option strategies are held" }] },
  identities: ["John Piper"],
  sourceReview: {
    "pifh": {"type":"book","people":["John Piper"]},
  },
} satisfies AuthorFile;
