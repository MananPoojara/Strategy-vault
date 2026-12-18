import type {AuthorFile} from '../author-files';

export default {
  order: 3171,
  author: { id: "vstanzione", name: "Vince Stanzione", tagline: "Dow Theory (article, part 3) · the primary trend confirmed by the Industrials and the Transports", books: [
    { id: "stdow", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Vince Stanzione - Dow Theory (Article)/(t)Stanzione, Vince - Dow  theory 3.pdf"], title: "Dow Theory (Part 3)", year: 2008, blurb: "Vince Stanzione · each Dow average turns up after a higher low and a close above the previous reaction high (reactions under 3% ignored); the primary trend changes only when the Industrials and the Transports agree; long the index while bullish, out while bearish; run here on the US indices with the Norgate Dow averages" }] },
  identities: ["Vince Stanzione"],
  profile: {
    "kind": "person",
    "mastery": ["Trend following", "Dow Theory"],
    "summary": "Vince Stanzione wrote a three-part article on Dow Theory. This profile rests on that article only.",
    "known_for": ["Dow Theory (article)"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "stdow": {"type":"article","people":["Vince Stanzione"]},
  },
} satisfies AuthorFile;
