import type {AuthorFile} from '../author-files';

export default {
  order: 3346,
  author: { id: "lomk", name: "Andrew Lo & Craig MacKinlay", tagline: "A Non-Random Walk Down Wall Street · the weekly contrarian portfolio", books: [
    { id: "lomk", sourceIds: [], title: "A Non-Random Walk Down Wall Street", year: 1999, blurb: "Lo & MacKinlay · ch.5: each week buy last week's losers and short its winners, in proportion to the gap from the market; run on the held US stocks, before costs, unverified" }] },
  identities: ["Andrew Lo","A. Craig MacKinlay"],
  sourceReview: {
    "lomk": {"type":"book","people":["Andrew Lo","A. Craig MacKinlay"]},
  },
} satisfies AuthorFile;
