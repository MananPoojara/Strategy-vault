import type {AuthorFile} from '../author-files';

export default {
  order: 2901,
  author: { id: "singer", name: "Jacob Singer", tagline: "Stocks & Commodities · strategies for daytrading", books: [
    { id: "singst", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V21/C08"], title: "Strategies For Daytrading, stop-entry reading (Singer, S&C V.21:8; labelled adaptation)", year: 2003, blurb: "Singer · the red-green strategy with its entry read as a stop order (half of yesterday's range from the open after a gap, no close condition), because the printed rule decides an intraday fill with that day's close" }, 
    { id: "singrg", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V21/C08"], title: "Strategies For Daytrading (Singer, S&C V.21:8; Traders' Tips AmiBroker code)", year: 2003, blurb: "Singer · the red-green strategy: a gap beyond yesterday's range that runs half that range from the open is bought (or sold short), exits by a 4 % stop or a target of yesterday's range" }] },
  identities: ["Jacob Singer"],
  profile: {
    "kind": "person",
    "mastery": [
      "Day trading",
      "Gap strategies"
    ],
    "summary": "Jacob Singer wrote 'Strategies For Daytrading' (Technical Analysis of Stocks & Commodities, August 2003). This profile rests on the Traders' Tips page of that issue that prints the red-green strategy as AmiBroker code.",
    "known_for": [
      "Red-green strategy"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "singrg": {"type":"article","people":["Jacob Singer"]},
    "singst": {"type":"article","sameWorkAs":"singrg","people":["Jacob Singer"]},
  },
} satisfies AuthorFile;
