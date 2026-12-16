import type {AuthorFile} from '../author-files';

export default {
  order: 3127,
  author: { id: "mdologa", name: "Mircea Dologa (Integrated Pitchfork Analysis)", tagline: "Pitchfork analysis and floor-pivot breakouts", books: [
    { id: "dolpiv", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/Dr. Mircea Dologa - Theory & Practice. Integrated Pithfork Analysis (Advanced Level), $229 (pitchforktrader.com)/Course_3_FULL.pdf"], title: "Short-Term Trading: Integrated Pitchfork Analysis, Advanced Level, Volume 3", year: 2009, blurb: "Dologa: the pre-arranged floor-pivot R2/S2 breakout (stop entry beyond R2, thirds out at R3, R4, R5, break-even after 1.5 ATR); the rule is coded but its minute result is withheld (more than 5% of trades turn on one minute); the pitchfork analysis is discretionary" }] },
  identities: ["Mircea Dologa"],
  sourceReview: {
    "dolpiv": {"type":"course_manual","people":["Mircea Dologa"]},
  },
} satisfies AuthorFile;
