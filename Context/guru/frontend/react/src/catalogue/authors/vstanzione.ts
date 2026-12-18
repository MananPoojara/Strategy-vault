import type {AuthorFile} from '../author-files';

export default {
  order: 3171,
  author: { id: "vstanzione", name: "Vince Stanzione", tagline: "Dow Theory (article, part 3) and spread trading · the primary trend confirmed by the Industrials and the Transports; the 40-day / 20-day moving average rules", books: [
    { id: "stdow", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Vince Stanzione - Dow Theory (Article)/(t)Stanzione, Vince - Dow  theory 3.pdf"], title: "Dow Theory (Part 3)", year: 2008, blurb: "Vince Stanzione · each Dow average turns up after a higher low and a close above the previous reaction high (reactions under 3% ignored); the primary trend changes only when the Industrials and the Transports agree; long the index while bullish, out while bearish; run here on the US indices with the Norgate Dow averages" },
    { id: "stspread", sourceIds: [], readerPaths: ["D050923 Making Money from Financial Spread Trading (Stanzione, 2002 edition), My Moving Average Rules p.63"], title: "Making Money from Financial Spread Trading", year: 2002, blurb: "Vince Stanzione, 2002 · enter long when the price goes up past the 40-day average, out when it goes below the 20-day average, the short mirrored; signals at the close, filled the next open; run here on the Nifty 50 and Bank Nifty daily series" }] },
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
    "stspread": {"type":"course_manual","people":["Vince Stanzione"]},
  },
} satisfies AuthorFile;
