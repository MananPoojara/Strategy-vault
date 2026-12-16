import type {AuthorFile} from '../author-files';

export default {
  order: 3156,
  author: { id: "rokeefe", name: "Ryan O'Keefe", tagline: "Making Money in Forex · the Sitcom System on daily bars", books: [
    { id: "okmm", sourceIds: [], readerPaths: [], title: "Making Money in Forex: Trade Like a Pro without Giving Up Your Day Job", year: 2010, blurb: "Ryan O'Keefe · chapter on the Sitcom System: 13-period smoothed average bias, bargain-day limit entry, 10 to 15 pip stop, trend-high limit, 1:3 reward filter" }] },
  identities: ["Ryan O'Keefe"],
  profile: {
    "kind": "person",
    "mastery": [
      "Forex trading",
      "Technical analysis"
    ],
    "summary": "Ryan O'Keefe wrote Making Money in Forex (Wiley, 2010). This profile rests on that book only.",
    "known_for": [
      "Making Money in Forex: Trade Like a Pro without Giving Up Your Day Job"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "okmm": {"type":"book","people":["Ryan O'Keefe"]},
  },
} satisfies AuthorFile;
