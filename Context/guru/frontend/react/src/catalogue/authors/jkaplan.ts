import type {AuthorFile} from '../author-files';

export default {
  order: 1818,
  author: { id: "jkaplan", name: "John Kaplan", tagline: "The Forex Miracle · System 2, daily Heiken Ashi and a 14-day EMA", books: [
    { id: "fxmir", sourceIds: [], readerPaths: ["Trading Knowledge I/John Kaplan - Forex Miracle System (theforexmiracle.com)/fxmir.pdf"], title: "The Forex Miracle", year: null, blurb: "Kaplan · System 2: the first white (red) Heiken Ashi bar crossing the 14-day EMA, stop order beyond its high (low) on the next bar, 100 pip stop · run on the Norgate euro, pound and Australian dollar futures as stand-ins for the spot pairs; System 1 (15-minute range) needs intraday spot FX and is not coded" }] },
  identities: ["John Kaplan"],
  sourceReview: {
    "fxmir": {"type":"book","people":["John Kaplan"]},
  },
} satisfies AuthorFile;
