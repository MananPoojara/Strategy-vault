import type {AuthorFile} from '../author-files';

export default {
  order: 3291,
  author: { id: "shrader", name: "Greg Shrader", tagline: "The Encrypted Key to the Markets \u00b7 the weekly 40-week average as the bull / bear switch, long above and short below (QQQQ charts)", books: [
    { id: "tekm", sourceIds: [], readerPaths: ["Trading Knowledge I/Greg Shrader - Encrypted Key to the Markets (cosmoeconomics.com)/GregShrader_EncryptedKeyToTheMarket.pdf"], title: "The Encrypted Key to the Markets: Master Trading Course, Level One", year: 2008, blurb: "Shrader \u00b7 chapter 1: long while the weekly close is above its 40-week average, short while below, reversing on the cross; the Fibonacci count chapters are not mechanical and not coded" }
  ] },
  identities: ["Greg Shrader"],
  sourceReview: {
    "tekm": {"type":"book","people":["Greg Shrader"]},
  },
} satisfies AuthorFile;
