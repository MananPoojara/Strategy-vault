import type {AuthorFile} from '../author-files';

export default {
  order: 3355,
  author: { id: "wolfinger", name: "Mark D. Wolfinger", tagline: "Create Your Own Hedge Fund · covered calls on index funds · cash-secured puts", books: [
    { id: "wolfhf", sourceIds: [], readerPaths: ["D012716 Wolfinger, Create Your Own Hedge Fund (Wiley, 2005)"], title: "Create Your Own Hedge Fund", year: 2005, blurb: "Wolfinger · Ch. 15-16: covered calls written the day after each monthly expiry, with three optional rolls; cash-secured puts, then covered calls on assigned shares. Runs on SPY, QQQ and IWM with real option prices" }] },
  identities: ["Mark D. Wolfinger", "Mark Wolfinger"],
  profile: {
    "kind": "collection",
    "mastery": ["option writing"],
    "summary": "Mark D. Wolfinger wrote Create Your Own Hedge Fund (Wiley, 2005) on writing options against exchange traded funds. This profile rests on that book only.",
    "known_for": ["Create Your Own Hedge Fund"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "wolfhf": {"type":"book","people":["Mark D. Wolfinger"]},
  },
} satisfies AuthorFile;
