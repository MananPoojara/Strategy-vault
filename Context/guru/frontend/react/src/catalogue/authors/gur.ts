import type {AuthorFile} from '../author-files';

export default {
  order: 3190,
  author: { id: "gur", name: "Michael Gur", tagline: "The Symmetry Wave Trading Method · retracement waves of at least one ATR, entry at 90 percent of the reciprocal wave, ATR stops and targets (withheld)", books: [
    { id: "gursw", sourceIds: [], readerPaths: ["D012696 The Symmetry Wave Trading Method (Gur, Windsor Books 1993)"], title: "The Symmetry Wave Trading Method", year: 1993, blurb: "Michael Gur, Windsor Books 1993 · chapter 3 rules and the corn example: only retracement waves of at least one ATR(10) count, entry at 90 percent of the previous reciprocal Symmetry Wave, stops of 1 to 2 ATR and targets of 1.5 to 4 ATR by parameter set; run on the Norgate corn continuous contract; withheld because the wave grouping needs more than four readings" }] },
  identities: ["Michael Gur"],
  sourceReview: {
    "gursw": {"type":"book","people":["Michael Gur"]},
  },
} satisfies AuthorFile;
