import type {AuthorFile} from '../author-files';

export default {
  order: 2053,
  author: { id: "gkleinman", name: "George Kleinman", tagline: "The New Commodity Trading Guide · the Voice from the Tomb wheat dates run here on continuous wheat", books: [
    { id: "nctg", sourceIds: [], title: "The New Commodity Trading Guide", year: 2009, blurb: "Kleinman · sell or buy wheat at the close of six fixed dates, risking 15 cents to make 15 cents; and his Natural Number day-trading method" },
  ]},
  identities: ["George Kleinman"],
  profile: {
    "kind": "person",
    "mastery": [
      "Commodity futures",
      "Seasonal trading"
    ],
    "summary": "George Kleinman is a commodity trader and the author of The New Commodity Trading Guide. This profile covers the Voice from the Tomb wheat dates of chapter 4.",
    "known_for": [
      "The New Commodity Trading Guide"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "nctg": {"type":"book","people":["George Kleinman"]},
  },
} satisfies AuthorFile;
