import type {AuthorFile} from '../author-files';

export default {
  order: 3173,
  author: { id: "heydt", name: "Michael Heydt", tagline: "Python and pandas for finance · the Zipline dual moving average demonstration algorithm", books: [
    { id: "hmdma", sourceIds: [], readerPaths: ["#Pre Final Folder/AFL For Checking/Jitin Own Folder/#Jitin/Reference/Documents/Programming/Python/Michael Heydt - Mastering pandas for Finance_ Master pandas, an open source Python Data Analysis Library, for financial data analysis-Packt Publishing (2015).pdf"], title: "Mastering pandas for Finance", year: 2015, blurb: "Heydt · chapter 7: the 100-day over 400-day moving average crossover on AAPL (Zipline demonstration); the PEP / KO pairs trade of the same chapter (z-score 2 in, 0.5 out, on the SPY calendar with the vault's PEP and KO files; three counted readings: the regression is reused between refreshes, orders fill on the next close, split-adjusted closes stand in for the book's Yahoo adjusted closes; the book's later actions differ on adjusted prices); the Google Trends rule is not coded" },
  ] },
  identities: ["Michael Heydt"],
  profile: {
    "kind": "person",
    "mastery": ["Python", "pandas", "Algorithmic trading demonstrations"],
    "summary": "Michael Heydt wrote a pandas for finance handbook with Zipline demonstration algorithms. This profile rests on that book only.",
    "known_for": ["Mastering pandas for Finance"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hmdma": {"type":"book","people":["Michael Heydt"]},
  },
} satisfies AuthorFile;
