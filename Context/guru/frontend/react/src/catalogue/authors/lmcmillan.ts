import type {AuthorFile} from '../author-files';

export default {
  order: 3351,
  author: { id: "lmcmillan", name: "Lawrence G. McMillan", tagline: "McMillan on Options · late-October and late-January seasonal buy points on the S&P 500; Profit with Options · T-bond versus S&P divergence (held)", books: [
    { id: "mcmop", sourceIds: ["D016961"], readerPaths: ["option books/McMillan_On_Options.pdf"], title: "McMillan on Options", year: 2004, blurb: "McMillan · Ch.5 seasonal buy points: long the S&P at the close of October 27 and out on November 2; long the close of the 18th trading day of January and out four or five days later; Arms Index averages, the VXO spike peak, the autumn correction and the XAU/gold, XOI/crude and utility/T-bond spreads (unverified)" },
    { id: "mcmil", sourceIds: ["D055167"], readerPaths: ["Trading Books/Lawrence McMillan - Profit With Options Essential Methods For Investing Success/Lawrence McMillan - Profit With Options Essential Methods For Investing Success.pdf"], title: "Profit with Options", year: 2002, blurb: "McMillan · Ch.4 System Trading: when the T-bond closes up and the S&P down over six days, buy the S&P at the open (and the reverse), with a 5-point stop then a 5-point trailing stop, out at the close once the two agree (held: the order of the stop and the trailing stop inside a daily bar decides the result; no results published)" }] },
  identities: ["Lawrence G. McMillan", "Larry McMillan"],
  profile: {
    "kind": "person",
    "mastery": ["Options", "Seasonality"],
    "summary": "Lawrence G. McMillan is an options strategist and the author of McMillan on Options. This profile rests on McMillan on Options and Profit with Options only.",
    "known_for": ["McMillan on Options", "Profit with Options"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mcmop": {"type":"book","people":["Lawrence G. McMillan"]},
    "mcmil": {"type":"book","people":["Lawrence G. McMillan"]},
  },
} satisfies AuthorFile;
