import type {AuthorFile} from '../author-files';

export default {
  order: 3122,
  author: { id: "jdmarkman", name: "J.D. Markman", tagline: "Swing Trading · chapter 1, the cup with handle · stock rule run on daily bars as a labelled application", books: [
    { id: "mkswt", sourceIds: [], readerPaths: ["J.D.Markman - Intro to TechAnalysis & Swing Trading/Markman, J.D. (2003)_Intro to TechAnalysis & Swing Trading.pdf"], title: "Swing Trading: Power Strategies to Cut Risk and Boost Profits (chapter 1, Intro to TechAnalysis & Swing Trading)", year: 2003, blurb: "HELD (six unstated choices, over the four allowed) · J.D. Markman · the cup with handle of chapter 1: a 20-50 percent cup over 8-12 weeks, a 8-20 percent handle over 1-4 weeks, a buy stop above the rim, a 5 percent stop and the cup height as the target; the other chart patterns of the chapter are drawn by eye and not coded" }] },
  identities: ["J.D. Markman"],
  profile: {
    "kind": "collection",
    "mastery": ["Swing trading"],
    "summary": "J.D. Markman wrote a book on swing trading with chart patterns. This profile rests on its first chapter only.",
    "known_for": ["Swing Trading"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mkswt": {"type":"book","people":["J.D. Markman"]},
  },
} satisfies AuthorFile;
