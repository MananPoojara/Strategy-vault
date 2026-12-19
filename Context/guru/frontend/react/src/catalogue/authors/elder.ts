import type {AuthorFile} from '../author-files';

export default {
  order: 380,
  author: { id: 'elder', name: 'Alexander Elder', tagline: 'Triple Screen, Impulse System, Force Index', books: [{ id: 'elcim', title: 'Come Into My Trading Room', year: 2002, blurb: 'Elder, 2002 · Impulse System, Triple Screen with Force Index' }, { id: 'eltfl', title: 'Trading for a Living', year: 1993, blurb: 'Elder, 1993 · original Triple Screen with Elder-ray, Force Index, smoothed ROC' }, { id: 'elee', title: "Entries & Exits", year: 2006, blurb: "Elder, 2006 · interviews; Schutzman's 89-day average / Bollinger / 34-day channel system is coded (the visual MACD-divergence exit dropped, four counted choices); one system needs a sentiment index, the rest have judged exits" }, { id: 'elsss', title: "Sell and Sell Short", year: 2008, blurb: "Elder, 2008 · selling methods without complete rules" }, { id: 'elsgee', title: "Study Guide for Entries & Exits", year: 2006, blurb: "Elder, 2006 · questions and answers, no complete rule" }, { id: 'elsgss', title: "Study Guide for Sell & Sell Short", year: 2008, blurb: "Elder, 2008 · questions and answers, no complete rule" }, { id: 'elsbs', readerPaths: ["Jitin/#Manan/Book Record/unzipped/Share/Technical Analysis Collection-20210920T070010Z-001.zip [67657e]/Technical Analysis Collection/Step by Step Trading - Alexander Elder (2015).pdf"], title: "Step by Step Trading", year: 2015, blurb: "Elder, 2015 · Kerry Lovvorn end-of-day system: buy when the close returns above the 8-bar EMA of the lows after more than two bars below it, sell on a close below it (coded); the Pullback, Reversal and Impulse-based systems use weekly and daily screens, Force Index, value zone and channel targets with more than four unstated choices and are not coded" }] },
  identities: ["Alexander Elder"],
  profile: {
    "kind": "person",
    "mastery": [
      "Trading psychology",
      "Indicators",
      "Position sizing & risk"
    ],
    "summary": "Dr. Alexander Elder is a psychiatrist turned trader, born in Leningrad, who received asylum in the US. His books organise trading around the 'three Ms' of Mind, Method and Money: psychology, multi-timeframe technical tactics and money management.",
    "known_for": [
      "Trading for a Living (1993)",
      "Triple Screen trading system",
      "Elder-ray and Force Index",
      "Come Into My Trading Room"
    ],
    "sources": [
      "https://www.wiley.com/en-us/Trading+for+a+Living%3A+Psychology%2C+Trading+Tactics%2C+Money+Management-p-9780471592242",
      "https://www.investopedia.com/articles/trading/03/040903.asp"
    ],
    "confidence": "high"
  },
  sourceReview: {
    "elcim": {"type":"book","people":["Alexander Elder"]},
    "eltfl": {"type":"book","people":["Alexander Elder"]},
    "elee": {"type":"book","people":["Alexander Elder"]},
    "elsss": {"type":"book","people":["Alexander Elder"]},
    "elsgee": {"type":"book","people":["Alexander Elder"]},
    "elsgss": {"type":"book","people":["Alexander Elder"]},
    "elsbs": {"type":"book","people":["Alexander Elder"]},
  },
} satisfies AuthorFile;
