import type {AuthorFile} from '../author-files';

export default {
  order: 50,
  author: { id: 'tharp', name: 'Van Tharp', tagline: 'Trading psychology, system design and position sizing. Books, articles and course workbooks are indexed separately; original portfolio results are not reproduced.', books: [
    { id: 'tharp', title: 'Trade Your Way to Financial Freedom', year: 1999, blurb: 'Tharp, 1999 · random entry with a 3x volatility trailing stop and the 55/21-day breakout run on indices, ETFs and stocks (declared application); the futures portfolio studies are not reproduced' },
    { id: 'tharp_super_trader', title: 'Super Trader', year: 2009, readerPaths:['Books/Van Tharp/Van Tharp - Super Trader.pdf'],sourceIds:['source-f34bbee982033423'],blurb:'Trading psychology, business planning and system development. Its source system examples and twenty-day volatility description remain separate from Trade Your Way to Financial Freedom.' },
    { id: 'tharp_system_workbook', title: 'Systems Development Workbook', year: null, readerPaths:['Books/Van Tharp/Van Tharp - Systems Development Workbook.PDF'],sourceIds:['source-be82b8940bd02f17'],blurb:'A workbook for defining and evaluating trading systems. Entry exercises and stop components do not establish complete strategy exits; edition and full execution review remain separate.' },
    { id: 'vtiss', title: 'VTI Swing Trading Course (notes)', year: 2015, readerPaths:['Swing Trading System/Notes/Part_I_Section_1_-_3-2015-12-07/Part I Section 1 - 3/1.17 Trading Glossary V2 - VTI Swing Course.pdf'], sourceIds:[], blurb:'Van Tharp Institute · Channeling (Williams %R(10) pullback above the 200-day MA) and Overreaction (ATR distance under the 10-day MA), long only, run on daily index bars as a declared adaptation of the ETF notes' },
    { id: 'ssff', title: 'Safe Strategies for Financial Freedom', year: 2004, blurb: 'Tharp, Barton and Sjuggerud, McGraw-Hill 2004 · Method 2 efficient stocks (60-day efficiency ratio 15 or more, volume above 200,000) held with a 25 percent trailing stop, run on one stock or ETF at a time (declared application); the bear-fund, shorting, net-current-asset and currency methods need data not held' },
  ] },
  identities: ["Brian June","D. R. Barton Jr.","Henry O. Pruden","John Burley","Steve Sjuggerud","Van Tharp"],
  profile: {
    "kind": "person",
    "mastery": [
      "Trading psychology",
      "Position sizing & risk",
      "System design & testing"
    ],
    "summary": "Van K. Tharp, PhD, was a trading coach from 1982 and founder of the Van Tharp Institute. He is known for work on trader psychology, self-sabotage and system development, with a strong focus on position sizing as the main driver of results.",
    "known_for": [
      "Trade Your Way to Financial Freedom",
      "R-multiples and expectancy",
      "Position sizing"
    ],
    "sources": [
      "https://vantharpinstitute.com/about-van-tharp/",
      "https://aiqsystems.com/van2pop.htm"
    ],
    "confidence": "high"
  },
  sourceReview: {
    "tharp": {"type":"book","people":["Van K. Tharp"]},
    "tharp_super_trader": {"type":"book","people":["Van K. Tharp"]},
    "tharp_system_workbook": {"type":"course_manual","people":["Van K. Tharp"]},
    "vtiss": {"type":"course_manual","people":["Van K. Tharp"]},
    "ssff": {"type":"book","people":["Van K. Tharp","D. R. Barton Jr.","Steve Sjuggerud"]},
  },
} satisfies AuthorFile;
