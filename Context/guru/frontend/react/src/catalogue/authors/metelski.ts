import type {AuthorFile} from '../author-files';

export default {
  order: 3353,
  author: { id: "metelski", name: "Dominik Metelski & Janusz Sobieraj", tagline: "Trading volume concentration in the S&P 500 · daily rotation into the 30 highest-volume stocks · run on the stocks the vault holds (to Sep 2020)", books: [
    { id: "mscvc", sourceIds: [], readerPaths: ["D034069 Metelski & Sobieraj, trading volume concentration (JRFM, MDPI reprint)"], title: "Trading Volume Concentration in the S&P 500", year: 2022, blurb: "Metelski & Sobieraj · hold the 30 S&P 500 stocks with the highest daily trading volume, membership re-ranked daily; the vault holds the stocks to Sep 2020, so the paper's 2020-2022 result is not reproduced" }] },
  identities: ["Dominik Metelski", "Janusz Sobieraj"],
  profile: {
    "kind": "collection",
    "mastery": ["Trading volume concentration"],
    "summary": "Dominik Metelski and Janusz Sobieraj published a paper on trading volume concentration in the S&P 500. This profile rests on that paper only.",
    "known_for": ["Trading volume concentration in the S&P 500"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mscvc": {"type":"article","people":["Dominik Metelski","Janusz Sobieraj"]},
  },
} satisfies AuthorFile;
