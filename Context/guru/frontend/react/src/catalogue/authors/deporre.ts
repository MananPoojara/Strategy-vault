import type {AuthorFile} from '../author-files';

export default {
  order: 2050,
  author: { id: "deporre", name: "James DePorre", tagline: "Invest Like a Shark · the 50-day average index-timing rule runs here, long or flat", books: [
    { id: "ilass", sourceIds: [], title: "Invest Like a Shark", year: 2006, blurb: "DePorre · buy when the index closes above its 50-day moving average, sell when it closes below" },
  ]},
  identities: ["James DePorre", "RevShark"],
  profile: {
    "kind": "person",
    "mastery": [
      "Swing trading",
      "Risk management"
    ],
    "summary": "James DePorre (RevShark) wrote Invest Like a Shark, a swing-trading memoir with a moving-average money-management rule. This profile covers the Nasdaq 50-day average timing rule.",
    "known_for": [
      "Invest Like a Shark"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ilass": {"type":"book","people":["James DePorre"]},
  },
} satisfies AuthorFile;
