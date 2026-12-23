import type {AuthorFile} from '../author-files';

export default {
  order: 2000,
  author: { id: "mikula", name: "Patrick Mikula", tagline: "Planetary aspect listings for short-term trading · coded for the futures the vault holds (in sample)", books: [
    { id: "pmepa", sourceIds: [], title: "Encyclopedia of Planetary Aspects for Short Term Trading", year: 1999, blurb: "Mikula, 1999 · for each listed futures market, the aspect days after which price rose or fell 1, 3 or 10 bars later (pp.311-321). One card; the author picked the aspects by a search over the same data, so it is not a test of them before 1999. BEFORE lines, cocoa (repeats coffee's figures), palladium/platinum and pork bellies are left out." }] },
  identities: ["Patrick Mikula"],
  profile: {
    "kind": "person",
    "mastery": ["Astrology", "Market forecasting"],
    "summary": "Patrick Mikula's 1999 encyclopedia lists, for US stocks and futures, the planetary aspects after which price most often rose or fell over the next 1, 3 or 10 daily bars. The listings were found by searching past data. This profile rests on the book itself.",
    "known_for": ["Encyclopedia of Planetary Aspects for Short Term Trading"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "pmepa": {"type":"book","people":["Patrick Mikula"]},
  },
} satisfies AuthorFile;
