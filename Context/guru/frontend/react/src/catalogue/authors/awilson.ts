import type {AuthorFile} from '../author-files';

export default {
  order: 3165,
  author: { id: "awilson", name: "Alex Wilson", tagline: "The Secret Forex Code Trading System · System 2 SAO on daily bars", books: [
    { id: "wsfc", sourceIds: [], readerPaths: ["META TRADER/MetaTrader/Alex Wilson - The Secret Forex Code Trading System (secretsforexcode.com)/guide.pdf"], title: "The Secret Forex Code Trading System", year: null, blurb: "Alex Wilson · System 2 SAO: 200 SMA, Awesome Oscillator colour change and Stochastic 5,3,3 through 50; two units, 100-pip stop, +100-pip target, break-even at +50 pips" }] },
  identities: ["Alex Wilson"],
  profile: {
    "kind": "person",
    "mastery": [
      "Forex trading systems"
    ],
    "summary": "Alex Wilson wrote The Secret Forex Code Trading System guide. This profile rests on that guide only.",
    "known_for": [
      "The Secret Forex Code Trading System"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "wsfc": {"type":"book","people":["Alex Wilson"]},
  },
} satisfies AuthorFile;
