import type {AuthorFile} from '../author-files';

export default {
  order: 3200,
  author: { id: "drummond", name: "Charles Drummond", tagline: "P&L and the T.R. · isolated and phantom highs and lows as stop-and-reverse levels (withheld)", books: [
    { id: "drtr", sourceIds: [], readerPaths: ["D057839 How to Make Money in the Futures Market ... and Lots of It (Drummond, 1979), pdf pp.250-254 and p.598"], title: "How to Make Money in the Futures Market ... and Lots of It", year: 1979, blurb: "Charles Drummond, 1979 · the T.R. system: a stop order one tick beyond the last isolated or phantom daily high or low, always in the market and reversing at the opposite T.R.; run on the Norgate back-adjusted futures; withheld because the position is reversed inside the entry bar in more than 5 percent of the trades" }] },
  identities: ["Charles Drummond"],
  sourceReview: {
    "drtr": {"type":"book","people":["Charles Drummond"]},
  },
} satisfies AuthorFile;
