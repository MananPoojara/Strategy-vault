import type {AuthorFile} from '../author-files';

export default {
  order: 3105,
  author: { id: "pattrd", name: "Pattern Trading Educational Services", tagline: "day-trader models · Model D, MACD and Bollinger centre line", books: [
    { id: "pattrd", sourceIds: [], readerPaths: ["Book Record/unzipped/Research/PatternTrading.rar [d06e26]/Model D.pdf"], title: "Pattern Trading Educational Services", year: 2002, blurb: "Model D: long while MACD is above its signal and price above the Bollinger centre line, short on the mirror; run on daily closes" }] },
  identities: ["Pattern Trading Educational Services"],
  profile: {
    "kind": "person",
    "mastery": [
      "Day trading models"
    ],
    "summary": "Pattern Trading Educational Services wrote Timing Solutions for Swing Traders. This profile rests on that book only.",
    "known_for": [
      "Pattern Trading"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "pattrd": {"type":"book","people":["Pattern Trading Educational Services"]},
  },
} satisfies AuthorFile;
