import type {AuthorFile} from '../author-files';

export default {
  order: 600,
  author: { id: "fontanills", name: "George A. Fontanills", tagline: "Optionetics founder and options educator · Volex bands, ROC/ADX momentum, volume and moving-average ETF systems from his courses with Tom Gentile", books: [
    { id: "fgitc", sourceIds: ["title-2c7a4a19e234e1ab"], title: "The Index Trading Course", year: 2006, blurb: "Fontanills & Gentile, 2006 · Volex bands, ROC/ADX momentum, QQQQ volume system, 10/20 EMA ETF system; seasonal rules repeat Kaeppel" },
    { id: "itcwb", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/George A.Fontanills & Tom Gentile - The Index Trading Course WorkBook/the index trading course workbook.pdf"], title: "The Index Trading Course Workbook", year: 2006, blurb: "Fontanills & Gentile, 2006 · DIA monthly expiration system (short the close before expiry after a lower Dow close; run on DIA); the workbook's other systems are exercises without full rules" },
    { id: "fgitsm", sourceIds: ["title-a07933c3570be209"], title: "Interactive Technical Trading Seminar (manual)", year: null, blurb: "Optionetics seminar manual · Reverse VolEx and volume-spike systems; Elliott-wave trades are proprietary" },
    { id: "fgsmc", sourceIds: ["title-516adf9252b9d55c"], title: "The Stock Market Course", year: 2001, blurb: "Fontanills & Gentile, 2001 · 50/200-day crossover; the VIX rule uses the old OEX index" },
    { id: "fgtofd", sourceIds: ["title-7310501fb0b6fb77"], title: "Trading Options For Dummies", year: 2008, blurb: "Fontanills, 2008 · 20/50-day EMA crossover example and the Select Sector SPDR tilt (weekly 3-month rank, SPY 50/200 filter); option strategies need data" },
    { id: "fgosc", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/George Fontanills & Tom Gentile - Optionetics System Center. Build Winning Systems Course Workbooks, $3995 (optionetics.com)/Optionetics - System Center - Build Winning Systems Volume 1.pdf", "Trading Courses,Seminars,Videos/George Fontanills & Tom Gentile - Optionetics System Center. Build Winning Systems Course Workbooks, $3995 (optionetics.com)/Optionetics - System Center - Build Winning Systems Volume 2.pdf", "Trading Courses,Seminars,Videos/George Fontanills & Tom Gentile - Optionetics System Center. Build Winning Systems Course Workbooks, $3995 (optionetics.com)/Optionetics - System Center - Build Winning Systems Volume 3.pdf"], title: "Optionetics System Center: Build Winning Systems (course workbooks)", year: 2008, blurb: "Optionetics, 2008 · 10/30 crossover, ADX/DMI breakout, 1010 new-low, Four Alarm Buy and Volume Spike systems, built in ProfitSource" },
    { id: "fgcom", sourceIds: [], readerPaths: ["#Process/Mastersheets/Readings/Research/VIKAS/Study Material/g/George Fontanills - Getting Started in Commodities/George Fontanills - Getting Started in Commodities.pdf"], title: "Getting Started in Commodities", year: 2007, blurb: "Fontanills, 2007 · live cattle seasonal: long Jul 31 to Nov 30, short Mar 31 to Jun 30 on the back-adjusted continuous contract; the printed year counts appear only on the unadjusted series (roll jumps) · soybeans: long February through April, short July through September (no counts printed)" },
    { id: "fontanills_tocw", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/George Fontanills - The Options Course. High Profit & Low Stress Trading Methods (2nd Ed.), $99 (optionetics.com)/George Fontanills - The Options Course. High Profit & Low Stress Trading Methods (2nd Ed.).pdf"], title: "The Options Course (2nd ed.)", year: 2005, blurb: "Fontanills, 2005 · long at-the-money straddle bought the Wednesday before the monthly jobs report and sold after it, on real SPY option quotes" }] },
  identities: ["George A. Fontanills"],
  profile: {
    "kind": "person",
    "mastery": [
      "Options",
      "Index trading",
      "Technical analysis"
    ],
    "summary": "George A. Fontanills founded the Optionetics trading-education company and wrote option and index trading courses, several with Tom Gentile. Most of his books teach option strategies (which need option prices); the Index Trading Course and the seminar manuals also state complete stock and ETF timing systems. This profile rests on the books themselves.",
    "known_for": [
      "The Options Course",
      "The Index Trading Course",
      "Trading Options For Dummies"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "fgitc": {"type":"book","people":["George A. Fontanills"]},
    "itcwb": {"type":"book","people":["George A. Fontanills","Tom Gentile"]},
    "fgitsm": {"type":"book","people":["George A. Fontanills"]},
    "fgsmc": {"type":"book","people":["George A. Fontanills"]},
    "fgtofd": {"type":"book","people":["George A. Fontanills"]},
    "fgosc": {"type":"course_manual","people":["George A. Fontanills","Tom Gentile"]},
    "fgcom": {"type":"book","people":["George A. Fontanills"]},
    "fontanills_tocw": {"type":"book","people":["George A. Fontanills"]},
  },
} satisfies AuthorFile;
